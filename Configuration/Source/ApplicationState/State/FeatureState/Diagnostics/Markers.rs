//! # LibraryMountain::ApplicationState::State::FeatureState::Diagnostics::Markers: custom document, status bar and SCM state
//!
//! ## Contract
//!
//! - `DiagnosticsMarkers`: holds custom documents and status bar items keyed by
//!   id.
//! - `GetCustomDocuments`/`AddOrUpdateCustomDocument`/`RemoveCustomDocument`:
//!   read, upsert and remove custom documents.
//! - `GetStatusBarItems`/`AddOrUpdateStatusBarItem`/`RemoveStatusBarItem`:
//!   read, upsert and remove status bar items.
//!
//! ## Limits
//!
//! - Removing an absent id is a no-op.

/// Marker-related state containing custom documents, status bar, and SCM state.
#[derive(Clone)]
pub struct DiagnosticsMarkers {
	/// Active custom documents organized by ID.
	#[cfg(not(feature = "ReactorDiagnostics"))]
	pub ActiveCustomDocuments: Arc<BBTreeMap<String, CustomDocumentStateDTO>>,

	/// Active status bar items organized by ID.
	#[cfg(not(feature = "ReactorDiagnostics"))]
	pub ActiveStatusBarItems: Arc<BBTreeMap<String, StatusBarDTO>>,

	/// `ReactorDiagnostics` mode: handle to the typed markers reactor, which
	/// solely owns the custom-document and status-bar state after start.
	#[cfg(feature = "ReactorDiagnostics")]
	pub Handle: Reactor::Handle::Handle,
}

pub mod ImplDefault;

pub mod GetCustomDocuments;

pub mod AddOrUpdateCustomDocument;

pub mod RemoveCustomDocument;

pub mod GetStatusBarItems;

pub mod AddOrUpdateStatusBarItem;

pub mod RemoveStatusBarItem;

/// Typed markers reactor (only compiled under `ReactorDiagnostics`).
#[cfg(feature = "ReactorDiagnostics")]
pub mod Reactor;

use std::sync::Arc;

use bbtree::BBTreeMap;
use Common::StatusBar::DTO::StatusBarDTORow as StatusBarDTO;

use crate::ApplicationState::DTO::Document::CustomDocumentStateDTO::DocumentCustomDocumentStateDTO as CustomDocumentStateDTO;
