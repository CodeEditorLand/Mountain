//! # LibraryMountain::Test::Discard: the silent-null gate over Mountain source
//!
//! ## Contract
//!
//! - `Source_Has_No_Silent_Null`: walks every `*.rs` under
//!   `Configuration/Source` and asserts
//!   `Store::Foundation::Discard::Scan_Source::Fn` reports `Silent == 0` for
//!   each file; fails naming the files and counts when any raw
//!   `Ok(Value::Null)` / `Ok(json!(null))` remains.
//! - `Typed_Acks_Are_Present`: asserts the tree carries at least one
//!   `Discard::Ack::Fn` call (`Typed > 0`), so the gate cannot pass by deletion
//!   alone.
//!
//! ## Limits
//!
//! - Counts syntactic forms only; `Discard::Ack::Fn` reason text is not proven
//!   semantically true.
//! - Does not scan `Configuration/Generated/Surface` (Maintain-owned),
//!   `Configuration/Build.rs` or `Test/`.
//!
//! Because: the Mountain conversion mission requires
//! `Scan_Source(...).Silent == 0` over Mountain source.

#[path = "Discard/Discard.rs"]
pub mod Discard;

#[path = "Discard/Support.rs"]
mod Support;
