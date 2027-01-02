//! # LibraryMountain::Environment::Language::ReactorProviders::Test::Surface: surface descriptor projection tests
//!
//! ## Contract
//!
//! - Covers the provider catalog projection into the canonical
//! - `Container<SurfaceKind>` descriptor rows and their measurement, and the
//! - negative control that the SurfaceDescriptor gate refuses a hand-written
//! - bridge row.
//!
//! ## Limits
//!
//! - Reads generated surface rows and validates their shape; no live extension
//! - host is involved.

pub mod DescriptorGate;

pub mod DescriptorRows;
