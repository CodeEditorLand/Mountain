//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::OutputChannels: output channel table
//!
//! ## Contract
//!
//! - `Struct`: holds `OutputChannels`, a `BBTreeMap<String,
//!   OutputChannelStateDTO>` keyed by channel id behind `Arc`.
//! - `GetAll() -> HashMap<String, OutputChannelStateDTO>`: clones every stored
//!   channel.
//! - `Get(<ID>) -> Option<OutputChannelStateDTO>`: clones the channel under
//!   `<ID>`, or `None` when absent.
//! - `AddOrUpdate(<ID>, <Channel>) -> ()`: inserts or replaces the channel.
//! - `Remove(<ID>) -> ()`, `Clear() -> ()`, `Count() -> usize` and
//!   `Contains(<ID>) -> bool`: mutate and report the table.
//! - `MUST` hand out clones: a value from `Get` or `GetAll` is detached from
//!   the stored channel.
//! - Refuses an unknown `<ID>`: `Get` returns `None` (mechanism: `Option`).
//!
//! ## Limits
//!
//! - `GetAll` collects into a `HashMap`, so its iteration order is unspecified.
//! - Does not validate `<Channel>` or cap the number of channels.

/// Output channels state containing channels by ID.
#[derive(Clone)]
pub struct Struct {
	/// Output channels organized by ID.
	pub OutputChannels:Arc<BBTreeMap<String, OutputChannelStateDTO>>,
}

pub mod ImplDefault;
pub mod GetAll;
pub mod Get;
pub mod AddOrUpdate;
pub mod Remove;
pub mod Clear;
pub mod Count;
pub mod Contains;

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use crate::ApplicationState::DTO::Surface::OutputChannelStateDTO::Struct as OutputChannelStateDTO;
use crate::dev_log;
