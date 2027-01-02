//! # LibraryMountain::Environment::Runtime::TerminalEnvironmentCollection::Types::ExtensionCollection: all environment variable mutations registered by a single extension

/// All environment variable mutations registered by a single extension.
///
/// Each extension gets one `ExtensionCollection` holding its mutations along
/// with persistence and description metadata.
#[derive(Clone, Default)]
pub struct TypesExtensionCollection {
	/// Whether these mutations survive a window reload.
	pub Persistent: bool,

	/// User-facing label for this collection.
	pub Description: Option<String>,

	/// Per-variable mutations registered by this extension.
	pub Mutators: BBTreeMap<String, Mutator>,
}

use std::sync::OnceLock;

use bbtree::unsync::BBTreeMap;
use serde_json::{Value, json};

use super::Mutator::TypesMutator as Mutator;
