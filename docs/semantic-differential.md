# Fixed-profile RDFLib/pySHACL differential

This is the bounded comparison required by A06.02 for the optional semantic
adapter already implemented in Align. It retains PurRDF as the native backend
and uses the established RDFLib/pySHACL stack as a development reference.
It adds no runtime backend, RDF parser, SHACL engine or general test runner.

## Reuse and exact dependencies

The retained upstream consumer
[`foi-o` at `7fc93ec6eece0241eeb30fefcb829aefece3bcb7`](https://github.com/edithatogo/foi-o/blob/7fc93ec6eece0241eeb30fefcb829aefece3bcb7/src/foi_o_nz/shacl_validation.py)
already uses RDFLib and pySHACL and distinguishes parse-only operation from
actual validation. Its domain helper uses RDFS inference and permits warning
severities. Importing that application or copying its wrapper would not match
Align's fixed profile. This test therefore calls the same established upstream
`Graph.parse` and `pyshacl.validate` APIs directly with explicit profile options.
No donor data or application code is copied.

The reference resolves the current stable compatible versions observed on
20 December 2026:

| Component | Exact reference | Licence/source evidence |
| --- | --- | --- |
| RDFLib | 7.6.0; release commit `8b32146a0f9cb748c2068662e50d02b42fc86dfd` | BSD-3-Clause in the installed wheel; [PyPI release](https://pypi.org/project/rdflib/7.6.0/) and [tag source](https://github.com/RDFLib/rdflib/tree/8b32146a0f9cb748c2068662e50d02b42fc86dfd) |
| pySHACL | 0.40.2; release commit `df57bd4390bd397811d7c2d3b7cf0e49cd21c189` | Apache-2.0 in the installed wheel; [PyPI release](https://pypi.org/project/pyshacl/0.40.2/) and [validation entry point](https://github.com/RDFLib/pySHACL/blob/df57bd4390bd397811d7c2d3b7cf0e49cd21c189/pyshacl/entrypoints.py) |
| PurRDF | Existing exact core/text/shapes 5.1.2; `REC_20170720` | Existing [adapter qualification and transitive licence boundaries](interchange.md); this comparison does not replace that review |

`tests/requirements-semantic-reference.lock` pins the complete selected Python
closure with wheel hashes: RDFLib 7.6.0, pySHACL 0.40.2, OWL-RL 7.6.2,
pyparsing 3.3.4, html5rdf 1.2.1, packaging 26.4, PrettyTable 3.19.0 and
wcwidth 0.9.6. The wcwidth reference is its pure Python wheel. The transitive
licences inspected from installed wheel files are W3C software/document notice
for OWL-RL; MIT for pyparsing, html5rdf and wcwidth; Apache-2.0 OR BSD-2-Clause
for packaging; and BSD-3-Clause for PrettyTable. Wheel/source identities and
licence files are retained with local qualification evidence. Installation is
not a security audit or legal clearance of a redistributed dependency closure.

The qualified reference interpreter is CPython 3.15.1 in its own environment.
Exact package/runtime mismatches fail. The reference does not modify the
canonical standards parser or production Rust dependency lock.

## What is compared

Both engines receive the same bounded Turtle bytes and fixed Align shapes.
The shape copy must match the native literal, and the emitted native observation
binds the core module, test, helper and every fixture by digest.

The 22 cases contain four conforming outcomes, 17 nonconforming outcomes and
one parse failure. Every nonconforming Python report must include the independently
specified focus node, property and SHACL constraint component. Native comparison
checks the same case identities, input bytes, parse/conformance category and
consistent zero/nonzero violation counts. Align's public native API exposes
aggregate counts; exact report messages, blank-node identifiers and detailed
violation-count equivalence are not claimed.

Two native exports of the existing synthetic support document exercise the
`proposed` and `documentary_reviewed` provenance labels. RDFLib must parse each
PurRDF serialization and find graph equality with an independently handwritten
12-triple graph. The graph specifies source/target direction, the directional
`full` relation, typed schema version, method/configuration and both PROV links.
The canonical JSON digest is independently recomputed. Each export must also
conform under pySHACL and retain its graph through an RDFLib Turtle round trip.
Neither label imports authority or admits a real documentary claim.

Reference validation explicitly disables inference, advanced features, rules,
JavaScript, imports and SPARQL remote mode. It uses local in-memory graphs, does
not allow warnings/infos to turn failure into conformance, and retains actual
reports. A parse-only result, missing dependency or validation failure cannot
pass as SHACL execution.

## Run and retain evidence

Use a dedicated environment based on the qualified CPython 3.15.1. The following
paths are caller-owned absolute paths outside the checkout:

```sh
"$PYTHON_3151" -m venv "$SEMANTIC_REFERENCE_ENV"
"$SEMANTIC_REFERENCE_ENV/bin/python" -m pip install --require-hashes --only-binary=:all: \
  -r tests/requirements-semantic-reference.lock

"$SEMANTIC_REFERENCE_ENV/bin/python" -I tests/semantic_reference_controls.py -v
"$SEMANTIC_REFERENCE_ENV/bin/python" -I tests/semantic_differential.py \
  --python-only --output "$ALIGN_EVIDENCE_ROOT/semantic-python-reference.json"
```

The reference-only command reports `python_reference_pass` and
`native_comparison.status=not_observed`. It never reports a successful
differential. The eight reader controls include changed source/inputs,
missing/duplicate evidence, inventory loss, an all-conforming validation bypass,
inconsistent counts, and provenance/direction changes that still pass SHACL.
Their synthetic reader observations are not native results.

The existing `semantic_validation` suite includes the native probe; it runs in
the existing all-feature native execution with `--nocapture`. The canonical
collector already inventories and executes that complete suite. Reuse those
actual log and inventory artifacts; a second full native build is unnecessary.
Then run:

```sh
"$SEMANTIC_REFERENCE_ENV/bin/python" -I tests/semantic_differential.py \
  --native-log "$NATIVE_ALL_FEATURE_LOG" \
  --native-inventory "$NATIVE_ALL_FEATURE_INVENTORY" \
  --output "$ALIGN_EVIDENCE_ROOT/semantic-differential.json"
```

The driver calls the existing `scripts/native_assurance.py` result reader,
requiring the complete Linux x86_64 all-feature inventory, matching results and
actual target marker. It then compares the one native semantic observation,
which must occur inside the active `semantic_validation` suite before its
result summary. Markers from another suite or after completion are rejected.
Empty, failed, skipped, filtered, duplicate or missing native results fail
through that existing reader. Source/fixture drift also fails. Outputs use
exclusive creation and must be external to the checkout.

The JSON output is raw command evidence for the existing collector and R10
receipt contract. Its contents do not authenticate a run by themselves.
Keep the actual command exit, log, inventory, source revision, timestamps,
runtime/lock/install identity and output digests with the canonical receipt.
Fresh independent review, hosted candidate checks and receiving-main acceptance
remain separate.

The deep verification lane now requires this comparison. Set
`ALIGN_SEMANTIC_PYTHON` to the isolated CPython 3.15.1 executable or pass
`--semantic-python` to `scripts/verify.py`. The existing API's optional default
does not disable the deep checks: an unprovisioned interpreter fails its runtime
gate. CI provisions a separate hash-locked environment using its existing
3.15.1 setup and includes it in the restricted standard-library probe.
The collector runs the eight reference controls with its nonempty/no-skip test
runner, validates their actual log through the native result reader, and then
requires both those controls and `native/results-all` before comparing the
already captured all-feature log and inventory. No second Rust run is added.

## Observed and pending scope

The initial isolated reference execution completed all 22 expected outcomes
under the pinned Python stack; the reader controls exercise the comparison
boundary. The expanded native probe was not executed locally because no retained
PurRDF build cache remained and local rebuilding would exceed available disk.
Its matching native execution and the full differential are explicitly pending
fresh hosted qualification. Earlier native adapter passes do not qualify these
new test bytes.

This is a comparison of a fixed SHACL Core profile and small synthetic graphs.
It does not establish arbitrary SHACL equivalence, named-graph support,
OWL/RDFS inference parity, import/network behavior, performance, source truth,
independent scientific evaluation, consumer acceptance or publication readiness.
Oxigraph, alternate storage backends and additional interchange formats remain
conditional on an actual consumer need. Removing the test-only Python
environment leaves the native adapter and canonical JSON recovery unchanged.
