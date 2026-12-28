//! # LibraryMountain::RPC::Service::Windows::Struct::New: window handle constructor

impl Struct {

	/// Creates a new window-management service handle.
	pub fn new() -> Self {
		Self { Windows:Arc::new(Mutex::new(BTreeMap::new())) }
	}
}

use std::{
	collections::BTreeMap,
	sync::{Arc, Mutex},
};

use super::super::Struct;
