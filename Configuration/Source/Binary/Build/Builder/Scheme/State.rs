//! # LibraryMountain::Binary::Build::Builder::Scheme::State: shared process-wide scheme state
//!
//! Router for the process-wide cache, service registry, response builders and
//! DNS port state; each child owns one state or builder module.

/// Static-asset response cache.
#[path = "Cache.rs"]
pub mod Cache;

/// Global service registry for `land://` domains.
#[path = "Registry.rs"]
pub mod Registry;

/// CORS and error response builders.
#[path = "Response.rs"]
pub mod Response;

/// DNS port managed state shared with the Mist DNS commands.
#[path = "DNSPort.rs"]
pub mod DNSPort;
