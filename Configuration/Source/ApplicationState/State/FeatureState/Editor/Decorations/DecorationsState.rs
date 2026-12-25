//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Decorations::DecorationsState: DecorationsState

/// Stores per-URI file decorations (git badges, error squiggles, custom
/// badges) and a registry of known decoration type keys.
#[derive(Clone)]
pub struct Struct {
	/// Decoration values keyed by document URI.
	Entries:Arc<BBTreeMap<String, Value>>,

	/// Tracks which decoration type keys have been registered so
	/// `setTextEditorDecorations` can auto-register unknown types instead
	/// of silently dropping their decorations.
	KnownTypeKeys:Arc<Mutex<std::collections::HashSet<String>>>,
}

pub mod ImplDefault;

pub mod GetDecoration;

pub mod SetDecoration;

pub mod ClearDecoration;

pub mod GetAll;

pub mod IsTypeKeyKnown;

pub mod RegisterTypeKey;

use std::{collections::HashMap, sync::Arc};

use bbtree::BBTreeMap;
use parking_lot::Mutex;
use serde_json::Value;

use crate::dev_log;
