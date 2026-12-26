//! # LibraryMountain::ApplicationState::State::FeatureState::Diagnostics::Markers: custom document, status bar and SCM state
//!
//! ## Contract
//!
//! - `Struct`: holds custom documents and status bar items keyed by id, SCM
//!   providers, groups and resources keyed by handle, and two `AtomicU32`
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
//! - Does not expose helpers for the SCM maps in this module; callers access
//!   the fields directly.
//! - Removing an absent id is a no-op.

/// Marker-related state containing custom documents, status bar, and SCM state.
#[derive(Clone)]
pub struct Struct {

	/// Active custom documents organized by ID.
	#[cfg(not(feature = "ReactorDiagnostics"))]
	pub ActiveCustomDocuments:Arc<BBTreeMap<String, CustomDocumentStateDTO>>,

	/// Active status bar items organized by ID.
	#[cfg(not(feature = "ReactorDiagnostics"))]
	pub ActiveStatusBarItems:Arc<BBTreeMap<String, StatusBarDTO>>,

	/// SCM providers organized by handle (handles are `u32`; the map key is
	/// `u64` because a thread-shared `BBTreeMap` needs a key with an inline
	/// key and only 64- and 128-bit integers have one).
	#[cfg(not(feature = "ReactorDiagnostics"))]
	pub SourceControlManagementProviders:Arc<BBTreeMap<u64, Provider::Struct>>,

	/// SCM groups organized by provider handle and group ID.
	#[cfg(not(feature = "ReactorDiagnostics"))]
	pub SourceControlManagementGroups:
		Arc<BBTreeMap<u64, HashMap<String, Group::Struct>>>,

	/// SCM resources organized by provider handle and group ID.
	#[cfg(not(feature = "ReactorDiagnostics"))]
	pub SourceControlManagementResources:
		Arc<BBTreeMap<u64, HashMap<String, Vec<Resource::Struct>>>>,

	/// Counter for generating unique SCM provider handles.
	#[cfg(not(feature = "ReactorDiagnostics"))]
	pub NextSourceControlManagementProviderHandle:Arc<AtomicU32>,

	/// Handle of the currently active SCM provider (0 = none selected).
	#[cfg(not(feature = "ReactorDiagnostics"))]
	pub ActiveSourceControlManagementProvider:Arc<AtomicU32>,

	/// `ReactorDiagnostics` mode: handle to the typed markers reactor, which
	/// solely owns the custom-document, status-bar and SCM state after start.
	#[cfg(feature = "ReactorDiagnostics")]
	pub Handle:Reactor::Handle::Handle,
}

pub mod ImplDefault;

pub mod GetNextSourceControlManagementProviderHandle;

pub mod GetCustomDocuments;

pub mod AddOrUpdateCustomDocument;

pub mod RemoveCustomDocument;

pub mod GetStatusBarItems;

pub mod AddOrUpdateStatusBarItem;

pub mod RemoveStatusBarItem;

/// Typed markers reactor (only compiled under `ReactorDiagnostics`).
#[cfg(feature = "ReactorDiagnostics")]
pub mod Reactor;

use std::{
	collections::HashMap,
	sync::{
		Arc,
		atomic::{AtomicU32, Ordering as AtomicOrdering},
	},
};

use bbtree::BBTreeMap;

use Common::{
	SourceControlManagement::DTO::{Group, Provider, Resource},
	StatusBar::DTO::Struct as StatusBarDTO,
};

use crate::{
	ApplicationState::DTO::Document::CustomDocumentStateDTO::Struct as CustomDocumentStateDTO,
	dev_log,
};
