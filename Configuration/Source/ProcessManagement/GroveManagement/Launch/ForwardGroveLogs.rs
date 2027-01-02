//! # LibraryMountain::ProcessManagement::GroveManagement::Launch::ForwardGroveLogs: forward Grove logs

use Hosted::Platform::Process::Supervisor::Log_Record::Log_Record;

/// Log forwarder for Grove stdout/stderr classification.
pub struct LaunchForwardGroveLogs {
	// Pattern matching for Grove log classification
}

impl LaunchForwardGroveLogs {
	/// A fresh Grove log forwarder.
	pub fn New() -> Self { Self {} }

	/// Classifies and forwards a correlated supervisor log record for Grove.
	pub fn Fn(&mut self, Record: &Log_Record) {
		crate::dev_log!("grove", "[Grove] {}", Record.Line.as_str());
	}
}
