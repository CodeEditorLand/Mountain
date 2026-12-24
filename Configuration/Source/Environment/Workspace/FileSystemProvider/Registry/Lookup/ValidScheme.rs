//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Registry::Lookup::ValidScheme: leaf

use std::collections::HashMap;
use once_cell::sync::Lazy;
use parking_lot::RwLock;
use serde_json::{Value, json};
use crate::dev_log;

use crate::Environment::Workspace::FileSystemProvider::Registry::State::Registry::Const as Registry;
/// Returns whether `Scheme` has valid URI-scheme syntax.
pub(in crate::Environment::Workspace::FileSystemProvider::Registry) fn Fn(Scheme:&str) -> bool {
	let mut Characters = Scheme.chars();

	let Some(First) = Characters.next() else {
		return false;
	};

	if !First.is_ascii_alphabetic() {
		return false;
	}

	Characters.all(|Character| {
		Character.is_ascii_alphanumeric()
			|| matches!(Character, '+' | '-' | '.')
	})
}
