//! # LibraryMountain::Binary::Host::SingleInstance::Deliver::Queue: pending queue accessor
//!
//! ## Contract
//!
//! - `Fn() -> &'static Mutex<Vec<Target::Enum>>`: returns the pending-target
//!   queue, initializing it on first use.
//!
//! ## Limits
//!
//! - Never returns `None`; initializes to an empty queue.

/// Returns the pending-target queue, initializing it on first use.
pub(super) fn Fn() -> &'static Mutex<Vec<Target>> {

	Pending.get_or_init(|| Mutex::new(Vec::new()))
}

use parking_lot::Mutex;

use super::Pending::Static as Pending;

use crate::Binary::Host::DeepLink::Parse::Target::Enum as Target;
