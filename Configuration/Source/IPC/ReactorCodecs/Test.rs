//! # LibraryMountain::IPC::ReactorCodecs::Test: schema-derived codec tests
//!
//! Leaves: `ArgValidation` (synthetic method validation), `Derivation`
//! (synthetic schema derivation and feature adaptation), `CanonicalCodecs`
//! (`ReactorSchema`: every signed canonical descriptor), `DescriptorCodecs`
//! (`ReactorCommands`: the twelve command wires, URI/path and `BufferBytes`
//! shapes and the decode-compatible validation mode) and the `Support` sample
//! generator.
//!
//! ## Contract
//!
//! - Canonical coverage iterates the live canonical schema; no method is
//!   hand-listed except a guarded well-known `authentication.getAccounts` row.
//! - Descriptor coverage iterates `ReactorCommands::Descriptor::All::Fn()`.
//!
//! ## Limits
//!
//! - Structural validation only; no handler is executed and no production
//!   decoder is invoked.

mod ArgValidation;

#[cfg(feature = "ReactorSchema")]
mod CanonicalCodecs;

mod Derivation;

#[cfg(feature = "ReactorCommands")]
mod DescriptorCodecs;

mod Support;
