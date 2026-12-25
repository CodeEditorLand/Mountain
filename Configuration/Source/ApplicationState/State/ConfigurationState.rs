//! # LibraryMountain::ApplicationState::State::ConfigurationState: configuration and memento state
//!
//! ## Contract
//!
//! - `Struct`: holds merged global and workspace configuration JSON, the
//!   in-memory `Memory` target layer, and global and workspace memento maps
//!   behind `Arc`.
//! - `SetGlobalValue(<path>, <value>) -> ()`: writes a dot-separated path via
//!   `MergedConfigurationStateDTO::SetValue`, creating nested objects and
//!   storing the value under the final segment of its parent.
//! - `MUST` mutate the locked configuration tree in place: the tree is moved
//!   into the DTO and put back, never cloned (mechanism: `std::mem::take`).
//! - Refuses an empty path or a path deeper than 50 dots in `SetGlobalValue`:
//!   logs a warning and leaves the configuration unchanged (mechanism: `match`
//!   on `Result`).
//! - `with_memory<R>(<closure>) -> R` / `GetMemoryConfiguration` /
//!   `SetMemoryConfiguration`: expose the locked in-memory configuration layer
//!   written by `ConfigurationTarget.Memory`; `Loading::Fn` merges it on top of
//!   the disk layers so a memory override survives every later disk write or
//!   re-merge.
//! - `MUST` expose global and workspace configuration, memento get/set/clear
//!   and whole-map replace helpers.
//! - `with_global<R>(<closure>) -> R` / `with_workspace<R>(<closure>) -> R`:
//!   run the closure with the locked configuration tree and no clone;
//!   `GetGlobalConfiguration`/`GetWorkSpaceConfiguration` clone out through
//!   them, and hot paths read through the closure instead of cloning the whole
//!   tree.
//!
//! ## Limits
//!
//! - `GetGlobalValue` looks up a literal top-level key, not a dot path.
//! - `MemoryConfiguration` is process-local and is not persisted; it is cleared
//!   only when the process exits.
//!
//! Implementation detail: `ReplaceMemento` is a private helper used only by the
//! `Struct` memento methods in this module.

/// Configuration and storage state.
#[derive(Clone)]
pub struct Struct {
	/// Merged global configuration from all sources.
	pub GlobalConfiguration:Arc<Mutex<serde_json::Value>>,

	/// Merged workspace configuration from all sources.
	pub WorkspaceConfiguration:Arc<Mutex<serde_json::Value>>,

	/// In-memory configuration overrides written with the `Memory` target.
	/// Merged on top of the disk layers on every re-merge and read.
	pub MemoryConfiguration:Arc<Mutex<serde_json::Value>>,

	/// Global memento storage for crash recovery.
	pub MementoGlobalStorage:Arc<BBTreeMap<String, serde_json::Value>>,

	/// Workspace memento storage for crash recovery.
	pub MementoWorkSpaceStorage:Arc<BBTreeMap<String, serde_json::Value>>,
}

mod ReplaceMemento;

pub mod ImplDefault;

pub mod with_global;

pub mod with_workspace;

pub mod with_memory;

pub mod GetGlobalConfiguration;

pub mod SetGlobalConfiguration;

pub mod GetWorkSpaceConfiguration;

pub mod SetWorkSpaceConfiguration;

pub mod GetMemoryConfiguration;

pub mod SetMemoryConfiguration;

pub mod GetGlobalValue;

pub mod SetGlobalValue;

pub mod GetGlobalMemento;

pub mod SetGlobalMemento;

pub mod GetGlobalMementoValue;

pub mod SetGlobalMementoValue;

pub mod GetWorkSpaceMemento;

pub mod SetWorkSpaceMemento;

pub mod GetWorkSpaceMementoValue;

pub mod SetWorkSpaceMementoValue;

pub mod ClearWorkSpaceMementoValue;

pub mod ClearGlobalMemento;

pub mod ClearWorkSpaceMemento;

use std::{collections::HashMap, sync::Arc};

use bbtree::BBTreeMap;
use parking_lot::Mutex;

use crate::{
	ApplicationState::DTO::Workspace::MergedConfigurationStateDTO::Struct as MergedConfigurationStateDTO,
	dev_log,
};
