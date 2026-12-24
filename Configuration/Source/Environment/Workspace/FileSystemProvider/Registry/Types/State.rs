//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Registry::Types::State: leaf

use std::collections::HashMap;
use once_cell::sync::Lazy;
use parking_lot::RwLock;
use serde_json::{Value, json};
use crate::dev_log;

use super::Registration::Struct as Registration;
use super::super::State::Registry::Const as Registry;
/// Registry state keyed in both directions so unregister-by-handle works.
#[derive(Default)]
pub(in crate::Environment::Workspace::FileSystemProvider::Registry) struct Struct {
	pub(in crate::Environment::Workspace::FileSystemProvider::Registry) ByScheme:HashMap<String, Registration>,

	pub(in crate::Environment::Workspace::FileSystemProvider::Registry) ByHandle:HashMap<u64, String>,
}
