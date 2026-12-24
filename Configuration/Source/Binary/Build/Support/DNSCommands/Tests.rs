//! # LibraryMountain::Binary::Build::Support::DNSCommands::Tests: DNS DTO round-trips
//!
//! ## Contract
//!
//! - `MUST` prove the DNS DTO structs round-trip through JSON with their field
//!   values preserved; each child owns one DTO round-trip proof.
//!
//! ## Limits
//!
//! - Test-only; no production behaviour.

mod DNSServerInfoSerialization;

mod ZoneRecordSerialization;

mod ForwardAllowListSerialization;

mod DNSHealthStatusSerialization;

mod DNSResolutionResultSerialization;
