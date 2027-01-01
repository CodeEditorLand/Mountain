//! # LibraryMountain::Transport::RendererAdapter::Contract::gRPCEmitter: renderer event sink
//!
//! ## Contract
//!
//! - `ContractgRPCEmitter`: event sink attached by `RendererService` while a
//!   renderer stream is open.
//!
//! ## Limits
//!
//! - Compiled only under `RouteCocoon`.

/// Event sink attached by `RendererService` while a renderer stream is open.
#[cfg(feature = "RouteCocoon")]
pub type ContractgRPCEmitter =
	Arc<dyn Fn(&str, Value) -> Result<(), String> + Send + Sync>;

use std::sync::Arc;

use serde_json::Value;
