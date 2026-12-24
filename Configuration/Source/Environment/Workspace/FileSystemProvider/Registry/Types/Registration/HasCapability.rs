//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Registry::Types::Registration::HasCapability: leaf

use std::collections::HashMap;
use once_cell::sync::Lazy;
use parking_lot::RwLock;
use serde_json::{Value, json};
use crate::dev_log;
use super::super::super::super::Struct as Registration;

impl Registration {
/// Whether every bit of `Flag` is set in `Capabilities`.
	pub fn HasCapability(&self, Flag:u64) -> bool {
		self.Capabilities & Flag == Flag
	}
}
