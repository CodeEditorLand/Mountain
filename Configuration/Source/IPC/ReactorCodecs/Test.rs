//! # LibraryMountain::IPC::ReactorCodecs::Test: schema-derived codec tests
//!
//! Leaves: `ArgValidation` (synthetic method validation), `Derivation`
//! (synthetic schema derivation and feature adaptation), `CanonicalCodecs`
//! (`ReactorSchema`: every signed canonical descriptor), `DescriptorCodecs`
//! (`ReactorCommands`: the twelve file command wires, URI/path and
//! `BufferBytes` shapes and the decode-compatible validation mode),
//! `DomainDescriptorCodecs` (`ReactorDomainCommands`: all 145 domain command
//! wires, the shared `ArgKind` shape mapping and the merged central table),
//! `DomainCanonicalCodecs` (`ReactorDomainCommands` + `ReactorSchema`: the
//! canonical method codecs derived from synthesized domain signatures) and the
//! `Support` sample generator.
//!
//! ## Contract
//!
//! - Canonical coverage iterates the live canonical schema; no method is
//!   hand-listed except a guarded well-known `authentication.getAccounts` row.
//! - Descriptor coverage iterates `ReactorCommands::Descriptor::All::Fn()` and
//!   `ReactorDomainCommands::Descriptor::All::Fn()`.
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

#[cfg(feature = "ReactorDomainCommands")]
mod DomainDescriptorCodecs;

#[cfg(all(feature = "ReactorSchema", feature = "ReactorDomainCommands"))]
mod DomainCanonicalCodecs;

mod Support;
