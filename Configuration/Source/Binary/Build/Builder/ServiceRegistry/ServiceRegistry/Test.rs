//! # LibraryMountain::Binary::Build::Builder::ServiceRegistry::ServiceRegistry::Test: registry unit tests
//!
//! ## Contract
//!
//! - `MUST` prove registration, lookup, listing, unregistration, overwrite and
//!   TLS port resolution of the local service registry; each child owns one
//!   proof.
//!
//! ## Limits
//!
//! - Test-only; no production behaviour.

mod TestRegisterAndLookup;

mod TestLookupNonexistent;

mod TestAllServices;

mod TestUnregister;

mod TestOverwriteRegistration;

mod TestTLSService;

mod TestDefaultTLSPort;
