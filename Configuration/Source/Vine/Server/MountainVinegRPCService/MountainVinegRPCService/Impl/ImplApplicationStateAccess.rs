//! # LibraryMountain::Vine::Server::MountainVinegRPCService::MountainVinegRPCService::Impl::ImplApplicationStateAccess: state access trait
//!
//! ## Contract
//!
//! - `EmbedderName(&self) -> &'static str`: answers
//!   `crate::TauriConfig::ProductName`.
//!
//! ## Limits
//!
//! - Single constant answer.

impl Vine::Host::ApplicationStateAccess::Trait for Struct {

	fn EmbedderName(&self) -> &'static str { crate::TauriConfig::ProductName }
}

use super::super::Struct;
