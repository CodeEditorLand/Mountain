//! # LibraryMountain::IPC::WindAdvancedSync::UI::WindAdvancedSync::Reactor::PerformanceStats::Command: Command

use serde_json::Value;

use tokio::sync::oneshot;

/// Typed commands accepted by the performance-stats reactor.
pub enum Command {

	/// Stamps `last_update` in milliseconds, adds 10 to `connection_uptime`,
	/// publishes the new snapshot and replies with the serialized snapshot.
	Tick {
		/// Completes with the serialized stats after the new snapshot has been
		/// published, or `None` when serialization fails.
		reply:oneshot::Sender<Option<Value>>,
	},
}
