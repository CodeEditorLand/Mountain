//! # LibraryMountain::RPC::Legacy::Processes: legacy child-process RPC placeholder
//!
//! ## Contract
//!
//! - `Struct`: child-process service handle; compiled only when the
//!   `child-processes` feature is enabled (mechanism: `#[cfg]` feature gate).
//! - `New::Fn() -> Self` (`new`) and `ImplDefault`: construct the unit handle.
//! - Legacy/unreachable: no live caller references `RPC::Processes`; child
//!   process management is owned by the `ProcessManagement` modules. The module
//!   is retained only so the `child-processes` feature flag still compiles and
//!   can be removed together with the feature in a later release.
//!
//! ## Limits
//!
//! - Does not implement spawn, stdio or signal operations: the handle has no
//!   methods beyond `new`.
//! - Nothing is exported without the `child-processes` feature.
//! - Unreachable dead scaffolding: no production or test source constructs this
//!   handle.
/// Child-process management service handle.
#[cfg(feature = "child-processes")]
pub struct Struct;

#[cfg(feature = "child-processes")]
pub mod New;

#[cfg(feature = "child-processes")]
pub mod ImplDefault;
