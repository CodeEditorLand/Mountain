//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Decorations::DecorationsState: DecorationsState

/// Stores per-URI file decorations (git badges, error squiggles, custom
/// badges) and a registry of known decoration type keys.
///
/// Default mode keeps both aggregates behind shared interior-mutable
/// containers. `ReactorDecorations` replaces them with one handle per
/// aggregate: `Entries` reaches the decoration entries reactor and
/// `KnownTypeKeys` reaches the type-key reactor.
#[derive(Clone)]
pub struct DecorationsDecorationsState {
	/// Decoration values keyed by document URI.
	#[cfg(not(feature = "ReactorDecorations"))]
	Entries: Arc<BBTreeMap<String, Value>>,

	/// Decoration values keyed by document URI, owned by the entries reactor
	/// in `ReactorDecorations` mode.
	#[cfg(feature = "ReactorDecorations")]
	Entries: Reactor::EntryHandle::Handle,

	/// Tracks which decoration type keys have been registered so
	/// `setTextEditorDecorations` can auto-register unknown types instead
	/// of silently dropping their decorations.
	#[cfg(not(feature = "ReactorDecorations"))]
	KnownTypeKeys: Arc<Mutex<bbtree::unsync::BBTreeSet<String>>>,

	/// Tracks which decoration type keys have been registered, owned by the
	/// type-key reactor in `ReactorDecorations` mode.
	#[cfg(feature = "ReactorDecorations")]
	KnownTypeKeys: Reactor::TypeKeyHandle::Handle,

	/// Typed provider-registration broker: one owner per decoration type key.
	pub Registrations:
		Common::Generated::ProviderRegistration::Provider_Registration,
}

pub mod ImplDefault;

pub mod GetDecoration;

pub mod SetDecoration;

pub mod ClearDecoration;

pub mod GetAll;

pub mod IsTypeKeyKnown;

pub mod RegisterTypeKey;

/// Typed decoration reactors (only compiled under `ReactorDecorations`).
#[cfg(feature = "ReactorDecorations")]
pub mod Reactor;

use std::sync::Arc;

use bbtree::BBTreeMap;
use parking_lot::Mutex;
use serde_json::Value;

use crate::dev_log;
