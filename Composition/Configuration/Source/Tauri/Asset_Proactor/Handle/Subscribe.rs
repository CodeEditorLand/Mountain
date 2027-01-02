//! # MountainComposition::Tauri::Asset_Proactor::Handle::Subscribe: observe every newly published snapshot

impl super::Struct {
	/// Observe every newly published snapshot (progress, counters, ledgers).
	pub fn Subscribe(&self) -> tokio::sync::watch::Receiver<Arc<Snapshot>> {
		self.Inner.View.subscribe()
	}
}

use std::sync::Arc;

use crate::Tauri::Asset_Proactor::View::Snapshot::Struct as Snapshot;
