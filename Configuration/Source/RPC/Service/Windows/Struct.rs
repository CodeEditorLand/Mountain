//! # LibraryMountain::RPC::Service::Windows::Struct: window-management handle

use std::{
	collections::BTreeMap,
	sync::{Arc, Mutex},
};

use super::WindowRecord;

/// Window-management service handle.
#[derive(Clone)]
pub struct Struct {
	/// Registered windows keyed by label.
	Windows:Arc<Mutex<BTreeMap<String, WindowRecord::Struct>>>,
}

/// Window record mutation and construction methods.
pub mod Control;

/// Window record query methods.
pub mod Query;
