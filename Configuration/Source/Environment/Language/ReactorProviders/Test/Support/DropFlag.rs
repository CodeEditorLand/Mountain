//! # LibraryMountain::Environment::Language::ReactorProviders::Test::Support::DropFlag: DropFlag

/// Sets a flag when the provider future is dropped.
pub struct Struct(pub Arc<AtomicBool>);

impl Drop for Struct {
	fn drop(&mut self) { self.0.store(true, Ordering::SeqCst); }
}

use std::sync::{
	Arc,
	atomic::{AtomicBool, Ordering},
};
