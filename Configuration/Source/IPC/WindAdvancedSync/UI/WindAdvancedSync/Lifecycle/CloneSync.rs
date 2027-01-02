//! # LibraryMountain::IPC::WindAdvancedSync::UI::WindAdvancedSync::Lifecycle::CloneSync: clone sync for async tasks

impl UIWindAdvancedSync {
	/// Clone sync for async tasks
	pub(in crate::IPC::WindAdvancedSync) fn CloneSync(
		&self,
	) -> WindAdvancedSync {
		WindAdvancedSync {
			document_sync: self.document_sync.clone(),

			performance_stats: self.performance_stats.clone(),

			real_time_updates: self.real_time_updates.clone(),

			runtime: self.runtime.clone(),

			ui_state_sync: self.ui_state_sync.clone(),
		}
	}
}

use super::*;
