//! # LibraryMountain::ApplicationState::State::ExtensionState::ExtensionRegistry: command and provider-handle registry
//!
//! ## Contract
//!
//! - `Struct`: holds the command map, the `AtomicU32` provider-handle counter
//!   (starts at 1), extension scan paths and enabled proposed APIs.
//! - `GetNextProviderHandle() -> u32`: returns the current counter and
//!   increments it; logs a warning above `u32::MAX / 2`.
//! - `RegisterCommand`/`UnregisterCommand`: insert or remove a command by name.
//! - `GetExtensionScanPaths`/`SetExtensionScanPaths`/`AddExtensionScanPath`:
//!   read, replace or append scan paths.
//! - `EnableProposedAPI`: appends an API name to an extension's list, creating
//!   the list when absent.
//!
//! ## Limits
//!
//! - Unregistering an absent command is a no-op; registration overwrites a
//!   same-named command.
//! - `SetEnabledProposedAPIs` replaces the whole map by removing every key then
//!   inserting the new entries.
//! - The handle counter is relaxed and wraps at `u32::MAX`.

/// Extension registry containing command registry and provider handle state.
#[derive(Clone)]
pub struct Struct {
	/// Registered commands keyed by name.
	pub CommandRegistry:Arc<BBTreeMap<String, CommandHandler<Wry>>>,

	/// Counter for generating unique provider handles.
	pub NextProviderHandle:Arc<AtomicU32>,

	/// Paths to scan for extensions.
	pub ExtensionScanPaths:Arc<Mutex<Vec<PathBuf>>>,

	/// Enabled proposed APIs for extensions.
	pub EnabledProposedAPIs:Arc<BBTreeMap<String, Vec<String>>>,
}

pub mod ImplDefault;
pub mod GetNextProviderHandle;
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

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::AtomicU32;
use std::sync::atomic::Ordering as AtomicOrdering;
use bbtree::BBTreeMap;
use parking_lot::Mutex;
use tauri::Wry;
use crate::Environment::CommandProvider::Types::CommandHandler::Enum as CommandHandler;
use crate::dev_log;
