//! # LibraryMountain::RPC::Service::Windows::Struct::New: window handle constructor

impl Struct {
	/// Creates a new window-management service handle.
	pub fn new() -> Self {
		Self { Windows:Arc::new(Mutex::new(BBTreeMap::new())) }
	}
}

use std::sync::{Arc, Mutex};

use super::super::Struct;

use bbtree::unsync::BBTreeMap;
