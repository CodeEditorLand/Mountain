//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Registry::Types::State: registry state keyed in both directions so unregister-by-handle works

/// Registry state keyed in both directions so unregister-by-handle works.
#[derive(Default)]
pub(crate) struct TypesStateRow {
	pub(crate) ByScheme: bbtree::unsync::BBTreeMap<String, Registration>,

	pub(crate) ByHandle: bbtree::unsync::BBTreeMap<u64, String>,
}

use once_cell::sync::Lazy;
use parking_lot::RwLock;
use serde_json::{Value, json};

use crate::dev_log;
use super::{
	super::State::Registry::Const as Registry,
	Registration::TypesRegistration as Registration,
};
