//! # LibraryMountain::IPC::Cancellation::State::Registry: in-flight table
//!
//! ## Contract
//!
//! - `StateRegistryType`: correlation id -> admitted request. Cloned out of the managed IPC
//!   server so a dispatch task can hold it without borrowing Tauri state across
//!   an await.
//!
//! ## Limits
//!
//! - `Arc`-shared `BBTreeMap`; bounded by `InflightLimit::Const`.

/// Correlation id -> admitted request. Cloned out of the managed IPC server so
/// a dispatch task can hold it without borrowing Tauri state across an await.
pub type StateRegistryType = Arc<BBTreeMap<String, InFlight::StateInFlight>>;

use std::sync::Arc;

use bbtree::BBTreeMap;

use super::InFlight;
