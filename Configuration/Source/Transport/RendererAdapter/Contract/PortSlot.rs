//! # LibraryMountain::Transport::RendererAdapter::Contract::PortSlot: lazy port slot
//!
//! ## Contract
//!
//! - `Fn() -> &'static RwLock<Option<Arc<dyn
//!   RendererTransport::ContractRendererTransport>>>`: the process-wide port
//!   slot, initialized on first use.
//!
//! ## Limits
//!
//! - Initializes to `None`; no transport until `Install::Fn` or `Bind::Fn`.

/// The process-wide port slot.
pub(in super::super) fn Fn() -> &'static RwLock<
	Option<Arc<dyn RendererTransport::ContractRendererTransport>>,
> {
	Port::Const.get_or_init(|| RwLock::new(None))
}

use std::sync::Arc;

use parking_lot::RwLock;

use super::{Port, RendererTransport};
