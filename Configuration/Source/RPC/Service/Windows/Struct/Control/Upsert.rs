//! # LibraryMountain::RPC::Service::Windows::Struct::Upsert: insert or replace a window

use super::super::super::WindowRecord;
use super::super::Struct;

impl Struct {
	/// Inserts or replaces one window record.
	pub fn Upsert(&self, Record:WindowRecord::Struct) {
		let mut Guard = self
			.Windows
			.lock()
			.unwrap_or_else(|Poisoned| Poisoned.into_inner());

		let _ = Guard.insert(Record.Label.clone(), Record);
	}
}
