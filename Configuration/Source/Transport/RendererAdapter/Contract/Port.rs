//! # LibraryMountain::Transport::RendererAdapter::Contract::Port: process-wide transport slot
//!
//! ## Contract
//!
//! - `Const`: process-wide active renderer transport.
//!
//! ## Limits
//!
//! - One transport at a time; private to `RendererAdapter`.

/// Process-wide active renderer transport.
pub(in super::super) static Const: OnceLock<
	RwLock<Option<Arc<dyn RendererTransport::ContractRendererTransport>>>,
> = OnceLock::new();

use std::sync::{Arc, OnceLock};

use parking_lot::RwLock;

use super::RendererTransport;
