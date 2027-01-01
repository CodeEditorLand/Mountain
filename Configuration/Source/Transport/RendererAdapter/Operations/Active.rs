//! # LibraryMountain::Transport::RendererAdapter::Operations::Active: active transport lookup
//!
//! ## Contract
//!
//! - `Fn() -> Option<Arc<dyn RendererTransport::ContractRendererTransport>>`: the active renderer
//!   transport, when one is installed.
//!
//! ## Limits
//!
//! - Clones the `Arc`; returns `None` before any `Install::Fn` or `Bind::Fn`.

/// The active renderer transport, when one is installed.
pub fn Fn() -> Option<Arc<dyn RendererTransport::ContractRendererTransport>> {

	PortSlot::Fn().read().clone()
}

use std::sync::Arc;

use super::super::Contract::{PortSlot, RendererTransport};
