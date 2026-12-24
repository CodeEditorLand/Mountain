//! # Track::Pipeline::Observation: the derived model as an export
//!
//! ## Contract
//!
//! - `Schema::Const`: the schema name this export is written against.
//! - `Fn::Fn(Root, Model, Upstream) -> Result<String, String>`: serialises one
//!   derived model as `TrackObservation/v1` JSON - producer, inputs with size
//!   and SHA-256 digest, domains, bindings, findings, demands, and the channel,
//!   contract, dispatch, event, feature, file type, policy, priority, lifetime,
//!   lookup and representation sections.
//! - `MUST` give every input its content digest, and fail rather than omit a
//!   row when an input file is missing (mechanism: `Result` + `?`).
//! - Refuses a capability, codec, encoding, contract or channel derivation
//!   error by returning `Err` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - The `FileType`, `Dispatch`, `Feature`, `Policy`, `Event` and `Priority`
//!   sections degrade to `{"State": "Unavailable"}` instead of failing the
//!   export.
//! - The `Contract` and `Channel` sections are `Unavailable` when their source
//!   file is absent, and the capability section demands reconciliation when no
//!   Editor path was supplied.
//! - `NoLocalCheckObserved` and `Unresolved` findings become demands; other
//!   finding kinds are only listed.
//!
//! Implementation detail: `Digest` is private and used by `Fn` alone.

pub mod Schema;

pub mod Fn;

pub mod Digest;
