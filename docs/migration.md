# Incremental migration and parity

Align's first migration boundary is a versioned, bounded contract around
retained behavior. The existing implementation remains callable. A new Rust
implementation does not replace an original result, environment or consumer
until its exact scope has passed the corresponding acceptance.

## Slice register

| Slice | Rust-side scope | Reference route | Current acceptance boundary |
| --- | --- | --- | --- |
| Typed documentary input | Versioned objects, invalid states, stable JSON and bounded input/output | Independent public contract fixtures | Establishes the new public API, not historical analytical parity. |
| Evidence disposition | Validated broker context passed to the existing shared gate | Pinned public `evidence-gate` and its retained independent Python disposition reference | Check all 256 Boolean combinations and ordered reasons; independently test Align's evidence validation. |
| Graph validation and analytics | Direction, endpoints, typed assertions, bounded traversal and explicit coverage denominators | Hand-computable public fixtures plus a narrow operator-bound retained reference where compatible | The public fixture suite and retained-reference replay have separate outcomes. |
| Existing consumer cutover | One named caller and the smallest supported interface | Existing consumer's old implementation in its authorized environment | Held until actual shadow execution, per-result comparison and rollback are recorded. No caller is retired by this document. |

Before a slice executes, record exact old/new source identities, callable,
caller, fixture inventory, rights, environment, protocol and rollback target.
Keep private reference details only in the private companion. The work package
owns a bounded slice rather than all historical methods at once.

## Comparison contract

Freeze expected behavior before examining candidate differences:

1. Compare identifiers, editions, relation kinds, directions, premise sets,
   review states, missingness, discrete counts and contractual ordering exactly.
2. Compare all returned records, absent records and failures. An omitted result
   is not an equal result, and unavailable/timeout is not an empty successful map.
3. Treat `unknown`, `negative`, `not applicable` and an empty eligible population
   as different states. Preserve numerator and denominator separately.
4. Preserve proposed and reviewed records separately. Graph reachability,
   similarity or a successful source check does not make a reviewed equivalence.
5. Use exact integer arithmetic for counts. Any numeric tolerance requires a
   preregistered reason and scope; do not widen it after seeing discrepancies.
6. Repeat deterministic cases with the same input/configuration and record the
   actual inventory and results. Stable sorting must not erase a meaningful
   input ordering contract.

The generic bridge is a protocol boundary, not an oracle. A synthetic stand-in
can exercise unavailable, bad-output, cancellation and timeout behavior; its
success cannot be reported as execution of the real retained implementation.

## Public process protocol

The optional `process-bridge` feature carries one JSON request and response with
`schema_version: 1` and a `payload` value. A response includes a nonempty
`method_revision` to identify the actual retained implementation; a protocol
version alone does not identify its behavior. The operator supplies executable
path and arguments through the trusted caller API, never from deserialized
source documents or model output.

The bridge bounds request, response and diagnostic bytes, elapsed time and
cancellation. It launches an executable directly without shell interpolation.
The initial process implementation supports Linux/Unix and uses process-group
cleanup; other platforms return an explicit unsupported outcome. A process
group is cleanup machinery, not a sandbox for arbitrary untrusted programs.
Only an operator-selected trusted reference executable belongs at this boundary.

The caller validates response identity, supported schema and payload semantics
before comparing results. A missing method identity, malformed/truncated output,
nonzero exit, timeout, cancellation or unavailable runtime stays visible. No
failure becomes a successful empty map or a silent fallback.

The [public disposition reference adapter](../tests/fixtures/reference/README.md)
provides a concrete retained implementation for this protocol. Its batch
payload contains one to 256 unique Boolean-case identifiers; its response
binds the original source revision and returns each original disposition.
Native-versus-reference comparison of that complete Boolean domain qualifies
the selected public policy boundary. It does not substitute for private
historical mapping replay or a production consumer cutover.

## Historical replay

Historical analysis qualification requires the original permitted inputs,
recorded output oracle and compatible qualified runtime. Preserve those bytes
and use their original checks. A new dependency resolution, modern interpreter,
hash-inventory check or numerically close output cannot silently substitute
for a strict historical replay.

The private reference inventory and original reproduction commands remain in
their authorized location. A public receipt may state only a cleared scope
and outcome; it must not disclose private identities or restricted result data.
Missing environment, source permission, input or comparison evidence is a held
task, not successful A01.03/A07.03 acceptance.

Private-source work was explicitly authorized on 20 December 2026. The selected frozen reference has now passed its original-runtime replay with unchanged source and replay-copy inventories and independent review; see the [public-safe outcome](../conductor/reviews/2026-12-20-retained-reference-replay.json). Paired consumer shadow/rollback, later releases and upstream reception retain their separate receipts. Public function-level disposition replay and synthetic bridge checks do not establish whole-track A01 or A07 completion.

## Discrepancies and impact

| Disposition | Required action |
| --- | --- |
| Rust implementation defect | Repair the same candidate; retain failing input and rerun the full affected contract. |
| Intentional method change | Assign a new analytical version, explain the changed behavior and apply the relevant scientific evaluation gate. |
| Unsupported scope | Return a typed unsupported result; retain the existing supported path and document the limit. |
| Unresolved difference | Keep the slice held and the old caller active. Do not select whichever result appears preferable. |

A discrepancy report binds input/edition, old/new revisions, configuration,
runtime and the complete affected result inventory. Public test failures use
synthetic or cleared examples. Restricted evidence remains private.

## Shadow operation and rollback

Use an actual consumer for A07.05. Run the retained and candidate paths on the
same permitted input without overwriting its existing outputs. Compare values,
errors, provenance, missingness and order. Record which path supplied the live
consumer output; a demonstration example is not evidence of a caller cutover.

Rollback restores the previously accepted caller binding, implementation,
configuration and outputs. Exercise that restoration and replay the consumer
contract before switching a real caller. Deleting a temporary adapter requires
proof that every required caller has migrated and the historical oracle is
still accessible. Preserving an oracle does not require running a duplicate
production engine.

## Gate reconciliation

- A01.03 needs observed historical replay; source inspection is insufficient.
- A02.04 needs actual bounded bridge behavior, including failure paths.
- A03 needs independently validated evidence before constructing gate flags.
- A04 needs independent graph and denominator checks, not snapshots produced
  only by the implementation under test.
- A07.03 needs actual paired runs for the selected retained scope.
- A07.05/.06 need real consumer rollback/caller evidence before cutover/retirement.
- Each track's review and receiving tasks require exact candidate and main
  evidence through the existing Conductor owner.

The [A07 plan](../conductor/tracks/A07-migration-and-parity/plan.md),
[acceptance recipes](../conductor/acceptance-recipes.md) and
[maturity criteria](../conductor/maturity.md) remain authoritative. Optional
retrieval, model, semantic or solver work adds acceptance only when included in
the migrated slice. Software parity does not itself establish a new scientific
claim or institutional approval.
