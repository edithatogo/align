"""Bounded JSON adapter for the unchanged public disposition reference."""

from __future__ import annotations

import json
from pathlib import Path
import runpy
import sys


MAX_REQUEST_BYTES = 1_048_576
MAX_CASES = 256
METHOD_REVISION = "rcagent.379669bbe71495bae9542cd4afa04dbd3edf7afc.gate_disposition"


def unique_object(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError("Duplicate JSON field")
        result[key] = value
    return result


def reject_constant(value):
    raise ValueError("Non-finite JSON value")


def parse_request(raw: bytes) -> list[int]:
    if not raw or len(raw) > MAX_REQUEST_BYTES:
        raise ValueError("Request size outside bounds")
    request = json.loads(
        raw.decode("utf-8"),
        object_pairs_hook=unique_object,
        parse_constant=reject_constant,
    )
    if type(request) is not dict or set(request) != {"schema_version", "payload"}:
        raise ValueError("Invalid request fields")
    if type(request["schema_version"]) is not int or request["schema_version"] != 1:
        raise ValueError("Unsupported schema version")
    payload = request["payload"]
    if type(payload) is not dict or set(payload) != {"bits"}:
        raise ValueError("Invalid payload fields")
    bits = payload["bits"]
    if type(bits) is not list or not 1 <= len(bits) <= MAX_CASES:
        raise ValueError("Invalid case count")
    if any(type(value) is not int or not 0 <= value <= 255 for value in bits):
        raise ValueError("Invalid Boolean case identifier")
    if len(set(bits)) != len(bits):
        raise ValueError("Duplicate case identifier")
    return bits


def response(bits: list[int]) -> dict:
    # This path is fixed by the adapter, never supplied in the request. The
    # local helper verifies the complete original source and licence hashes,
    # then compiles only its unchanged original gate_disposition function.
    helper = runpy.run_path(str(Path(__file__).with_name("generate_dm02_reference.py")))
    gate = helper["reference_function"]()
    bit_order = helper["BIT_ORDER"]
    cases = []
    for value in bits:
        flags = {name: bool(value & (1 << index)) for index, name in enumerate(bit_order)}
        cases.append({"bits": value, "disposition": gate(**flags)})
    return {"schema_version": 1, "method_revision": METHOD_REVISION, "payload": {"cases": cases}}


def main() -> None:
    try:
        bits = parse_request(sys.stdin.buffer.read(MAX_REQUEST_BYTES + 1))
    except (ValueError, UnicodeError, RecursionError):
        raise SystemExit("Invalid public reference request") from None
    try:
        result = response(bits)
    except (OSError, ValueError, SyntaxError, KeyError, TypeError):
        raise SystemExit("Public reference unavailable or identity changed") from None
    print(json.dumps(result, sort_keys=True, separators=(",", ":"), allow_nan=False))


if __name__ == "__main__":
    main()
