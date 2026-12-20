//! Explicit, bounded access to an operator-selected retained implementation.
//!
//! The optional bridge invokes a trusted local executable directly. It is not a
//! sandbox and never selects an executable or falls back based on imported data.
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::ffi::OsString;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

/// Operator configuration, deliberately not deserializable from a mapping.
#[derive(Debug, Clone)]
pub struct ReferenceCommand {
    pub executable: PathBuf,
    pub arguments: Vec<OsString>,
}

/// Work limits for a single invocation, including diagnostic output.
#[derive(Debug, Clone, Copy)]
pub struct BridgeLimits {
    pub input_bytes: usize,
    pub output_bytes: usize,
    pub stderr_bytes: usize,
    pub timeout: Duration,
}
impl Default for BridgeLimits {
    fn default() -> Self {
        Self {
            input_bytes: 1_048_576,
            output_bytes: 1_048_576,
            stderr_bytes: 16_384,
            timeout: Duration::from_secs(10),
        }
    }
}

/// Versioned wire request; a concrete adapter defines its payload contract.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReferenceRequest {
    pub schema_version: u32,
    pub payload: Value,
}

/// The selected provider must identify its method and return an actual payload.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReferenceResponse {
    pub schema_version: u32,
    pub method_revision: String,
    pub payload: Value,
}

/// Redacted failure states. Captured private stderr is never exposed in errors.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BridgeError {
    Unsupported,
    InvalidConfiguration,
    InvalidRequest,
    InputLimit,
    MissingRuntime,
    SpawnFailed,
    Io,
    OutputLimit,
    DiagnosticLimit,
    Timeout,
    Cancelled,
    Failed,
    InvalidResponse,
    MethodMismatch,
}
impl std::fmt::Display for BridgeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for BridgeError {}

/// Execute one request with explicit source-method identity and no fallback.
pub fn invoke(
    command: &ReferenceCommand,
    request: &ReferenceRequest,
    expected_method: &str,
    limits: BridgeLimits,
    cancelled: &AtomicBool,
) -> Result<ReferenceResponse, BridgeError> {
    #[cfg(unix)]
    {
        unix::invoke(command, request, expected_method, limits, cancelled)
    }
    #[cfg(not(unix))]
    {
        let _ = (command, request, expected_method, limits, cancelled);
        Err(BridgeError::Unsupported)
    }
}

#[cfg(unix)]
mod unix {
    use super::*;
    use nix::fcntl::{FcntlArg, OFlag, fcntl};
    use nix::sys::signal::{Signal, killpg};
    use nix::unistd::Pid;
    use std::io::{ErrorKind, Read, Write};
    use std::os::fd::AsFd;
    use std::os::unix::process::CommandExt;
    use std::process::{Child, Command, Stdio};
    use std::sync::atomic::Ordering;
    use std::time::Instant;

    struct BoundedBuffer {
        bytes: Vec<u8>,
        limit: usize,
    }
    impl Write for BoundedBuffer {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            if bytes.len() > self.limit.saturating_sub(self.bytes.len()) {
                return Err(std::io::Error::other("input limit"));
            }
            self.bytes.extend_from_slice(bytes);
            Ok(bytes.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    // No pipe thread is joined: inherited descriptors cannot delay our timeout.
    struct Running(Child);
    impl Drop for Running {
        fn drop(&mut self) {
            if let Ok(pid) = i32::try_from(self.0.id()) {
                let _ = killpg(Pid::from_raw(pid), Signal::SIGKILL);
            }
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
    fn nonblocking(fd: &impl AsFd) -> Result<(), BridgeError> {
        let flags = fcntl(fd, FcntlArg::F_GETFL).map_err(|_| BridgeError::Io)?;
        fcntl(
            fd,
            FcntlArg::F_SETFL(OFlag::from_bits_truncate(flags) | OFlag::O_NONBLOCK),
        )
        .map_err(|_| BridgeError::Io)?;
        Ok(())
    }
    fn read_available(
        reader: &mut impl Read,
        bytes: &mut Vec<u8>,
        limit: usize,
        overflow: BridgeError,
    ) -> Result<bool, BridgeError> {
        let mut chunk = [0u8; 8192];
        loop {
            let available = (limit + 1 - bytes.len()).min(chunk.len());
            match reader.read(&mut chunk[..available]) {
                Ok(0) => return Ok(true),
                Ok(count) => {
                    if count > limit - bytes.len() {
                        return Err(overflow);
                    }
                    bytes.extend_from_slice(&chunk[..count]);
                }
                Err(error) if error.kind() == ErrorKind::WouldBlock => return Ok(false),
                Err(error) if error.kind() == ErrorKind::Interrupted => return Ok(false),
                Err(_) => return Err(BridgeError::Io),
            }
        }
    }

    pub(super) fn invoke(
        command: &ReferenceCommand,
        request: &ReferenceRequest,
        expected_method: &str,
        limits: BridgeLimits,
        cancelled: &AtomicBool,
    ) -> Result<ReferenceResponse, BridgeError> {
        if !command.executable.is_absolute()
            || command.arguments.len() > 64
            || expected_method.is_empty()
            || expected_method.len() > 256
            || limits.input_bytes == 0
            || limits.output_bytes == 0
            || limits.stderr_bytes == 0
            || limits.input_bytes > 16_777_216
            || limits.output_bytes > 16_777_216
            || limits.stderr_bytes > 1_048_576
            || limits.timeout.is_zero()
            || limits.timeout > Duration::from_secs(300)
        {
            return Err(BridgeError::InvalidConfiguration);
        }
        if cancelled.load(Ordering::Relaxed) {
            return Err(BridgeError::Cancelled);
        }
        if request.schema_version != 1 {
            return Err(BridgeError::InvalidRequest);
        }
        let mut input = BoundedBuffer {
            bytes: Vec::new(),
            limit: limits.input_bytes,
        };
        serde_json::to_writer(&mut input, request).map_err(|_| BridgeError::InputLimit)?;
        let start = Instant::now();
        let child = Command::new(&command.executable)
            .args(&command.arguments)
            .process_group(0)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| {
                if e.kind() == ErrorKind::NotFound {
                    BridgeError::MissingRuntime
                } else {
                    BridgeError::SpawnFailed
                }
            })?;
        let mut running = Running(child);
        let mut stdin = running.0.stdin.take();
        let mut stdout = running.0.stdout.take().ok_or(BridgeError::Io)?;
        let mut stderr = running.0.stderr.take().ok_or(BridgeError::Io)?;
        nonblocking(stdin.as_ref().ok_or(BridgeError::Io)?)?;
        nonblocking(&stdout)?;
        nonblocking(&stderr)?;
        let (mut written, mut stdout_done, mut stderr_done) = (0, false, false);
        let mut out = Vec::new();
        let mut diagnostics = Vec::new();
        loop {
            if cancelled.load(Ordering::Relaxed) {
                return Err(BridgeError::Cancelled);
            }
            if start.elapsed() >= limits.timeout {
                return Err(BridgeError::Timeout);
            }
            if let Some(writer) = stdin.as_mut() {
                match writer.write(&input.bytes[written..]) {
                    Ok(0) => return Err(BridgeError::Io),
                    Ok(count) => written += count,
                    Err(error)
                        if matches!(
                            error.kind(),
                            ErrorKind::WouldBlock | ErrorKind::Interrupted
                        ) => {}
                    Err(_) => return Err(BridgeError::Io),
                }
                if written == input.bytes.len() {
                    stdin = None;
                }
            }
            if !stdout_done {
                stdout_done = read_available(
                    &mut stdout,
                    &mut out,
                    limits.output_bytes,
                    BridgeError::OutputLimit,
                )?;
            }
            if !stderr_done {
                stderr_done = read_available(
                    &mut stderr,
                    &mut diagnostics,
                    limits.stderr_bytes,
                    BridgeError::DiagnosticLimit,
                )?;
            }
            if let Some(status) = running.0.try_wait().map_err(|_| BridgeError::Io)? {
                if !status.success() {
                    return Err(BridgeError::Failed);
                }
                if stdin.is_none() && stdout_done && stderr_done {
                    break;
                }
            }
            std::thread::sleep(Duration::from_millis(2));
        }
        let response: ReferenceResponse =
            serde_json::from_slice(&out).map_err(|_| BridgeError::InvalidResponse)?;
        if response.schema_version != 1
            || response.method_revision.is_empty()
            || response.payload.is_null()
        {
            return Err(BridgeError::InvalidResponse);
        }
        if response.method_revision != expected_method {
            return Err(BridgeError::MethodMismatch);
        }
        Ok(response)
    }
}
