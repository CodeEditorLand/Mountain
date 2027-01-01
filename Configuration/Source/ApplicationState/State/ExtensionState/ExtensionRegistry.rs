//! # LibraryMountain::ApplicationState::State::ExtensionState::ExtensionRegistry: command and provider-handle registry
//!
//! ## Contract
//!
//! - `ExtensionStateExtensionRegistryRow`: holds the command map, the
//!   provider-handle counter (starts at 1), extension scan paths and enabled
//!   proposed APIs.
//! - `GetNextProviderHandle() -> u32`: returns the current counter and
//!   increments it; logs a warning above `u32::MAX / 2`.
//! - `RegisterCommand`/`UnregisterCommand`: insert or remove a command by name.
//! - `GetExtensionScanPaths`/`SetExtensionScanPaths`/`AddExtensionScanPath`:
//!   read, replace or append scan paths.
//! - `EnableProposedAPI`: appends an API name to an extension's list, creating
//!   the list when absent.
//!
//! ## Storage modes
//!
//! - Default (`not(feature = "ReactorRegistry")`): the fields below are the
//!   shared `Arc<BBTreeMap<...>>` / `Arc<Mutex<Vec<PathBuf>>>` /
//!   `Arc<AtomicU32>` cells mutated in place; every writer is synchronous.
//! - `ReactorRegistry`: state is owned by two independent typed reactors in
//!   `Reactor`:
//!   - `Reactor::CommandRegistryReactor`: solely mutates the command map.
//!     Readers borrow the latest immutable `Arc<BBTreeMap<String,
//!     CommandHandler<Wry>>>` snapshot through `CommandRegistry` (`With`,
//!     `scan`, `read`); there is no mutex. `CommandHandler<Wry>` is `Clone`
//!     (`CommandProvider::Contract::ImplClone`), so each write publishes a
//!     fresh copy-on-write map snapshot rather than mutating readers' map.
//!   - `Reactor::StateReactor`: owns the scan-path vector, the enabled
//!     proposed-API map and the provider-handle counter, and publishes an
//!     immutable `Arc<Reactor::RegistrySnapshot::RegistrySnapshot>` through
//!     `Reactor::Latest` after every state write.
//! - `Default` never spawns a task: both handles start with empty snapshots and
//!   lazily start their actor on the first async write, so
//!   `ExtensionRegistry::ExtensionStateExtensionRegistryRow::default()` is
//!   valid outside a Tokio runtime.
//!
//! ## Reactor-mode signature changes
//!
//! - Under `ReactorRegistry` the writers `RegisterCommand`,
//!   `UnregisterCommand`, `SetExtensionScanPaths`, `AddExtensionScanPath`,
//!   `EnableProposedAPI`, `SetEnabledProposedAPIs` and `GetNextProviderHandle`
//!   are `async fn`: each sends a typed command to the owning actor and awaits
//!   its reply. Their default-mode signatures and bodies are unchanged.
//! - All read getters (`GetCommands`, `WithCommands`, `GetExtensionScanPaths`,
//!   `GetEnabledProposedAPIs`) stay synchronous in both modes.
//!
//! ## Limits
//!
//! - Unregistering an absent command is a no-op; registration overwrites a
//!   same-named command.
//! - `SetEnabledProposedAPIs` replaces the whole map by removing every key then
//!   inserting the new entries.
//! - The handle counter is relaxed and wraps at `u32::MAX` (reactor mode uses
//!   `wrapping_add`, matching the atomic's wrap).
//! - Command snapshots are copy-on-write: every registration clones the current
//!   handler table, so registration is O(n) per write in reactor mode.

/// Extension registry containing command registry and provider handle state.
#[cfg(not(feature = "ReactorRegistry"))]
#[derive(Clone)]
pub struct ExtensionStateExtensionRegistryRow {
	/// Registered commands keyed by name.
	pub CommandRegistry: Arc<BBTreeMap<String, CommandHandler<Wry>>>,

	/// Counter for generating unique provider handles.
	pub NextProviderHandle: Arc<AtomicU32>,

	/// Paths to scan for extensions.
	pub ExtensionScanPaths: Arc<Mutex<Vec<PathBuf>>>,

	/// Enabled proposed APIs for extensions.
	pub EnabledProposedAPIs: Arc<BBTreeMap<String, Vec<String>>>,
}

/// Extension registry containing command registry and provider handle state.
///
/// `ReactorRegistry` mode: the command map is owned by
/// `Reactor::CommandRegistryReactor` and reached through the `CommandRegistry`
/// handle, whose synchronous `With`/`scan`/`read` methods borrow the latest
/// immutable snapshot. Scan paths, enabled proposed APIs and the provider
/// handle counter are owned by `Reactor::StateReactor` and reached through
/// `State`.
#[cfg(feature = "ReactorRegistry")]
#[derive(Clone)]
pub struct ExtensionStateExtensionRegistryRow {
	/// Handle to the command registry reactor; reads borrow the latest
	/// immutable command-map snapshot and writes are typed commands.
	pub CommandRegistry: Reactor::CommandRegistryHandle::CommandRegistryHandle,

	/// Handle to the registry state reactor owning scan paths, enabled
	/// proposed APIs and the provider-handle counter.
	pub State: Reactor::StateHandle::StateHandle,
}

pub mod ImplDefault;

pub mod GetNextProviderHandle;

pub mod ResetProviderHandle;

pub mod WithCommands;

pub mod GetCommands;

pub mod RegisterCommand;

pub mod UnregisterCommand;

pub mod GetExtensionScanPaths;

pub mod SetExtensionScanPaths;

pub mod AddExtensionScanPath;

pub mod GetEnabledProposedAPIs;

pub mod SetEnabledProposedAPIs;

pub mod EnableProposedAPI;

/// Per-area typed extension registry reactors (only compiled under
/// `ReactorRegistry`).
#[cfg(feature = "ReactorRegistry")]
pub mod Reactor;

#[cfg(not(feature = "ReactorRegistry"))]
use std::{
	path::PathBuf,
	sync::{
		Arc,
		atomic::{AtomicU32, Ordering as AtomicOrdering},
	},
};

#[cfg(not(feature = "ReactorRegistry"))]
use bbtree::BBTreeMap;
#[cfg(not(feature = "ReactorRegistry"))]
use parking_lot::Mutex;
#[cfg(not(feature = "ReactorRegistry"))]
use tauri::Wry;

#[cfg(not(feature = "ReactorRegistry"))]
use crate::{
	Environment::CommandProvider::Types::CommandHandler::TypesCommandHandler as CommandHandler,
	dev_log,
};
