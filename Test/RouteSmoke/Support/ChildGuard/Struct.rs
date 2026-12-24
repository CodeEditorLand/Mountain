//! # LibraryMountain::Test::RouteSmoke::Support::ChildGuard::Struct: spawned child guard

/// Kills the spawned server on drop so a failed assertion never leaks it.
pub struct Struct(pub Option<Child>);

use std::process::Child;
