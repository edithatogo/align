# Retained process bridge

The `process-bridge` feature exposes `bridge::invoke` on Unix. The deterministic default library has no process or Python dependency. Non-Unix invocation returns `Unsupported`; broader platform qualification belongs to A20.

An operator supplies `ReferenceCommand` with an absolute executable path and separate arguments. The command cannot be deserialized from mapping input. Execution uses no shell interpolation and no fallback. Only trusted local adapters that retain their assigned process group are supported; this is not a sandbox for arbitrary executables.

The wire request is `{ "schema_version": 1, "payload": ... }`. A response must contain schema version 1, the exact expected `method_revision`, and a non-null payload. Unsupported versions, malformed/truncated output, wrong method identity, failed execution and missing runtime produce distinct redacted errors.

The default bounds are 1 MiB input, 1 MiB output, 16 KiB stderr and ten seconds. Explicit configuration has hard ceilings of 16 MiB input/output, 1 MiB diagnostics and 300 seconds. Input serialization is bounded while writing; nonblocking stdout/stderr reads stop at their own limits. An atomic cancellation flag is checked before and during execution. The provider runs in its own process group, which is terminated on return. Nonblocking pipe polling avoids reader threads or joins, so inherited pipe handles cannot prevent timeout or cancellation from returning. Deadlines are checked between bounded I/O polls and remain subject to OS scheduling; the directly launched process is also killed before it is reaped. Raw stderr is never returned in diagnostics or documentary records.

The application owns executable identity, authorization, dependency/environment preservation and private destinations. Tests use synthetic inputs and a rights-cleared retained public reference. They do not qualify restricted historical mapping datasets or authorize automatic caller cutover.
