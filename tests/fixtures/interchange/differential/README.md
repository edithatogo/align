# Public fixed-profile differential fixtures

These fixtures contain only synthetic documentary IDs and text. They reuse the
independently handwritten `../valid.ttl`; no private source, donor result,
scientific label or acceptance decision is included.

`cases.json` specifies 22 independently chosen expected outcomes: four conforming,
17 nonconforming and one Turtle parse failure. Edits must match exactly once.
Every nonconforming case specifies a focus node, property and SHACL constraint
component that the Python reference must actually report. Expectations are not
generated from either validator's result.

The cases cover explicit string datatypes, multiple source/target values,
documents without assertions, document/configuration digest patterns, required
fields, cardinalities, schema datatype/value, IRI node kind, empty methods, relation
and review-state enumerations, untyped linked assertions, unrelated/empty graphs,
and malformed syntax. A document without assertions is valid under the current
fixed shape; this says nothing about its documentary usefulness.

`documentary-shapes.ttl` is the existing Align shape, copied solely to give the
independent Python engine identical constraints. Both harnesses compare the
native literal with this file, ignoring only surrounding whitespace. Any other
shape drift fails. `sh:targetNode` ensures unrelated and empty data still receive
documentary constraint evaluation.

`projection.ttl` is a separately handwritten complete RDF graph for the existing
`tests/support/mod.rs` synthetic document. Only its document digest, known
configuration digest and exported review label are substituted. It specifies
mapping direction, the directional `full` relation and both PROV evidence links.
The reference checks the entire graph, not selected substrings. A conforming
shape alone would not detect a reversed mapping or removed PROV links; the
reader controls demonstrate both failures.

The native suite emits observations from real PurRDF calls. The reference driver
requires source/fixture hash correspondence and the existing complete native
suite reader before accepting a comparison. Reader controls use explicitly
synthetic observations and do not represent a native execution.

These fixtures qualify a bounded interoperability contract. They do not qualify
arbitrary SHACL, ontology semantics, source truth, rights, imported review
authority, named graphs, scientific accuracy or a performance claim.
