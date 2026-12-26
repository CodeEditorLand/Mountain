//! # LibraryMountain::Binary::Host::SingleInstance::Deliver::Submit: queue targets
//!
//! ## Contract
//!
//! - `Fn(<Targets>)`: appends the targets to the process-wide pending queue; an
//!   empty batch is ignored.
//!
//! ## Limits
//!
//! - Does not deduplicate; safe before the Tauri app exists.

/// Queues targets for delivery once the workbench is restored.
pub fn Fn(Targets:Vec<Target>) {

	if Targets.is_empty() {
		return;
	}

	Queue::Fn().lock().extend(Targets);
}

use super::Queue;

use crate::Binary::Host::DeepLink::Parse::Target::Enum as Target;
