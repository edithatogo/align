//! Deterministic, evidence-grounded documentary framework alignment.
//!
//! Documentary review does not grant clinical, institutional or operational authority.
//! Source text is supplied separately from the serialized document.
#![forbid(unsafe_code)]

#[cfg(feature = "process-bridge")]
pub mod bridge;
pub mod composition;
pub mod contracts;
pub mod evaluation;
pub mod evidence;
pub mod graph;
pub mod ingestion;
pub mod interchange;
pub mod lineage;
pub mod models;
pub mod retrieval;
