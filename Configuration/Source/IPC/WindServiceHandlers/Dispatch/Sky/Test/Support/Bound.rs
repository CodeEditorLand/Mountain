//! # LibraryMountain::IPC::WindServiceHandlers::Dispatch::Sky::Test::Support::Bound: the replay timeout bound

/// A replay that holds a state guard across `emit` blocks forever, so the
/// bound is what turns the hang into a failure instead of a stuck suite.
pub(in super::super) const Const: Duration = Duration::from_secs(2);

use std::time::Duration;
