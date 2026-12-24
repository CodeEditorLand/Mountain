use super::*;

impl Struct {

	/// Start performance monitoring
	pub(in crate::IPC::WindAdvancedSync) async fn StartPerformanceMonitoring(&self) {
		StartPerformanceMonitoring::Fn(self).await
	}
}
