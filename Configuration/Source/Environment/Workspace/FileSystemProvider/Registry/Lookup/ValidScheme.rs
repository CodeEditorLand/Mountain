//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Registry::Lookup::ValidScheme: leaf

/// Returns whether `Scheme` has valid URI-scheme syntax.
pub(crate) fn Fn(Scheme:&str) -> bool {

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

use std::collections::HashMap;

use once_cell::sync::Lazy;

use parking_lot::RwLock;

use serde_json::{Value, json};

use crate::{
	Environment::Workspace::FileSystemProvider::Registry::State::Registry::Const as Registry,
	dev_log,
};
