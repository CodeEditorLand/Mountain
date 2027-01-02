//! # LibraryMountain::IPC::WindAdvancedSync::UI::WindAdvancedSync::Lifecycle::StartPerformanceMonitoring: start performance monitoring

impl UIWindAdvancedSync {
	/// Start performance monitoring
	pub(in crate::IPC::WindAdvancedSync) async fn StartPerformanceMonitoring(
		&self,
	) {
		crate::IPC::WindAdvancedSync::Operations::StartPerformanceMonitoring::Fn(self).await
	}
}

use super::*;
