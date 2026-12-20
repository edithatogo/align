"""Contract checks for the public original-function process adapter."""

from __future__ import annotations

import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest


ROOT = Path(__file__).resolve().parent
METHOD = "rcagent.379669bbe71495bae9542cd4afa04dbd3edf7afc.gate_disposition"


def invoke(raw: bytes, root: Path = ROOT):
    return subprocess.run(
        [sys.executable, "-I", "-B", str(root / "dm02_bridge.py")],
        input=raw,
        capture_output=True,
        timeout=10,
        check=False,
    )


def request(bits):
    return json.dumps({"schema_version": 1, "payload": {"bits": bits}}).encode()


class PublicReferenceBridgeTests(unittest.TestCase):
    def test_all_256_cases_match_retained_original_table(self):
        expected = json.loads((ROOT / "dm02_truth_table.json").read_text())
        result = invoke(request(list(range(256))))
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(result.stderr, b"")
        actual = json.loads(result.stdout)
        self.assertEqual(set(actual), {"schema_version", "method_revision", "payload"})
        self.assertEqual(actual["schema_version"], 1)
        self.assertEqual(actual["method_revision"], METHOD)
        self.assertEqual(
            actual["payload"],
            {"cases": [{"bits": row["bits"], "disposition": row["expected"]} for row in expected["cases"]]},
        )
        canonical = json.dumps(actual, sort_keys=True, separators=(",", ":"), allow_nan=False) + "\n"
        self.assertEqual(result.stdout.decode(), canonical)

    def test_request_order_is_preserved(self):
        result = invoke(request([255, 48, 176, 0, 3]))
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(
            json.loads(result.stdout)["payload"]["cases"],
            [
                {"bits": 255, "disposition": "abstain"},
                {"bits": 48, "disposition": "candidate_for_review"},
                {"bits": 176, "disposition": "continue_bounded_step"},
                {"bits": 0, "disposition": "abstain"},
                {"bits": 3, "disposition": "escalate"},
            ],
        )

    def test_invalid_case_types_counts_and_duplicates_are_rejected(self):
        for bits in ([], [True], [False], [-1], [256], [1.0], ["1"], [None], [0, 0], list(range(257)), {}, 1):
            with self.subTest(bits=repr(bits)[:40]):
                result = invoke(request(bits))
                self.assertNotEqual(result.returncode, 0)
                self.assertEqual(result.stdout, b"")
                self.assertEqual(result.stderr, b"Invalid public reference request\n")

    def test_malformed_unknown_fields_and_duplicate_keys_are_rejected(self):
        invalid = (
            b"",
            b"not-json",
            b"\xff",
            b"[]",
            b'{"schema_version":true,"payload":{"bits":[0]}}',
            b'{"schema_version":1.0,"payload":{"bits":[0]}}',
            b'{"schema_version":2,"payload":{"bits":[0]}}',
            b'{"schema_version":1,"payload":{"bits":[0]},"extra":1}',
            b'{"schema_version":1,"payload":{"bits":[0],"extra":1}}',
            b'{"schema_version":1,"payload":{"bits":[NaN]}}',
            b'{"schema_version":1,"schema_version":1,"payload":{"bits":[0]}}',
            b'{"schema_version":1,"payload":{"bits":[0],"bits":[1]}}',
            b'{"schema_version":1,"payload":{"bits":[0]}} {}',
        )
        for raw in invalid:
            with self.subTest(raw=raw):
                result = invoke(raw)
                self.assertNotEqual(result.returncode, 0)
                self.assertEqual(result.stdout, b"")
                self.assertEqual(result.stderr, b"Invalid public reference request\n")

    def test_request_byte_limit_is_exact(self):
        raw = request([0])
        padded = raw + b" " * (1_048_576 - len(raw))
        self.assertEqual(invoke(padded).returncode, 0)
        rejected = invoke(padded + b" ")
        self.assertNotEqual(rejected.returncode, 0)
        self.assertEqual(rejected.stdout, b"")

    def test_modified_original_source_or_license_cannot_execute(self):
        for changed_name in ("rcagent_dm02.py", "LICENSE-rcagent.txt"):
            with self.subTest(changed_name=changed_name), tempfile.TemporaryDirectory() as tmp:
                temporary = Path(tmp)
                for name in ("dm02_bridge.py", "generate_dm02_reference.py", "rcagent_dm02.py", "LICENSE-rcagent.txt"):
                    shutil.copy2(ROOT / name, temporary / name)
                changed = temporary / changed_name
                changed.write_bytes(changed.read_bytes() + b"\n")
                result = invoke(request([0]), temporary)
                self.assertNotEqual(result.returncode, 0)
                self.assertEqual(result.stdout, b"")
                self.assertEqual(result.stderr, b"Public reference unavailable or identity changed\n")


if __name__ == "__main__":
    unittest.main()
