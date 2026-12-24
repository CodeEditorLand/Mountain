//! # LibraryMountain::ApplicationState::State::FeatureState::Diagnostics::Markers: custom document, status bar and SCM state
//!
//! ## Contract
//!
//! - `Struct`: holds custom documents and status bar items keyed by id,
//!   SCM providers, groups and resources keyed by handle, and two `AtomicU32`
//!   counters for the next SCM provider handle (starts at 1) and the active
//!   provider (0 = none).
//! - `GetNextSourceControlManagementProviderHandle() -> u32`: returns the
//!   current counter and increments it.
//! - `GetCustomDocuments`/`AddOrUpdateCustomDocument`/`RemoveCustomDocument`:
//!   read, upsert and remove custom documents.
//! - `GetStatusBarItems`/`AddOrUpdateStatusBarItem`/`RemoveStatusBarItem`:
//!   read, upsert and remove status bar items.
//!
//! ## Limits
//!
//! - Does not expose helpers for the SCM maps in this module; callers access the
//!   fields directly.
//! - Removing an absent id is a no-op.

/// Marker-related state containing custom documents, status bar, and SCM state.
#[derive(Clone)]
pub struct Struct {
	/// Active custom documents organized by ID.
	pub ActiveCustomDocuments:Arc<BBTreeMap<String, CustomDocumentStateDTO>>,

	/// Active status bar items organized by ID.
	pub ActiveStatusBarItems:Arc<BBTreeMap<String, StatusBarDTO>>,

	/// SCM providers organized by handle (handles are `u32`; the map key is
	/// `u64` because a thread-shared `BBTreeMap` needs a key with an inline
	/// key and only 64- and 128-bit integers have one).
	pub SourceControlManagementProviders:Arc<BBTreeMap<u64, Provider::Struct>>,

	/// SCM groups organized by provider handle and group ID.
	pub SourceControlManagementGroups:
		Arc<BBTreeMap<u64, HashMap<String, Group::Struct>>>,

	/// SCM resources organized by provider handle and group ID.
	pub SourceControlManagementResources:
		Arc<BBTreeMap<u64, HashMap<String, Vec<Resource::Struct>>>>,

	/// Counter for generating unique SCM provider handles.
	pub NextSourceControlManagementProviderHandle:Arc<AtomicU32>,

	/// Handle of the currently active SCM provider (0 = none selected).
	pub ActiveSourceControlManagementProvider:Arc<AtomicU32>,
}

pub mod ImplDefault;
pub mod GetNextSourceControlManagementProviderHandle;
pub mod GetCustomDocuments;
pub mod AddOrUpdateCustomDocument;
pub mod RemoveCustomDocument;
pub mod GetStatusBarItems;
pub mod AddOrUpdateStatusBarItem;
pub mod RemoveStatusBarItem;

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::AtomicU32;
use std::sync::atomic::Ordering as AtomicOrdering;
use bbtree::BBTreeMap;
use Common::SourceControlManagement::DTO::Group;
use Common::SourceControlManagement::DTO::Provider;
use Common::SourceControlManagement::DTO::Resource;
use Common::StatusBar::DTO::Struct as StatusBarDTO;
use crate::ApplicationState::DTO::Document::CustomDocumentStateDTO::Struct as CustomDocumentStateDTO;
use crate::dev_log;
