//! # LibraryMountain::Environment::Language::ReactorProviders::Test::Catalog: provider catalog tests
//!
//! ## Contract
//!
//! - Covers the fact-derived provider catalog: descriptor counts and relational
//! - coverage, the relay-derived `FileDecoration` kind, range formatting and
//! - generated feature fallback, generated camelCase registration wires,
//! - non-provider protocol mappings and manifest/generated protocol methods.
//!
//! ## Limits
//!
//! - These are fact-derived catalog mappings and declared metadata, not proof
//!   of
//! - VS Code provider behaviour; no live extension host is involved.

pub mod DescriptorsAndGaps;

pub mod FileDecorationRelay;

pub mod MainThreadRegistrationWires;

pub mod NonProviderProtocols;

pub mod ProtocolMethods;

pub mod RangeFormattingFallback;
