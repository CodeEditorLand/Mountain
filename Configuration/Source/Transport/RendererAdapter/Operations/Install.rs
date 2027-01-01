//! # LibraryMountain::Transport::RendererAdapter::Operations::Install: install transport
//!
//! ## Contract
//!
//! - `Fn(Transport:Arc<dyn RendererTransport::ContractRendererTransport>)`:
//!   installs `Transport` as the active renderer transport.
//!
//! ## Limits
//!
//! - Replaces any previously installed transport.

/// Installs `Transport` as the active renderer transport.
pub fn Fn(Transport: Arc<dyn RendererTransport::ContractRendererTransport>) {
	*PortSlot::Fn().write() = Some(Transport);
}

use std::sync::Arc;

use super::super::Contract::{PortSlot, RendererTransport};
