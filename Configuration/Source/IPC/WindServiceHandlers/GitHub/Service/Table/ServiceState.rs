//! # LibraryMountain::IPC::WindServiceHandlers::GitHub::Service::Table::ServiceState: process-wide lease table and pending-request cancellation flags

/// The process-wide lease table and pending-request cancellation flags.
pub(in crate::IPC::WindServiceHandlers::GitHub) struct Struct {
	pub(in crate::IPC::WindServiceHandlers::GitHub) Leases: BBTreeMap<String, Lease>,

	pub(in crate::IPC::WindServiceHandlers::GitHub) Pending: BBTreeMap<String, Arc<AtomicBool>>,
}

use std::sync::{Arc, atomic::AtomicBool};

use bbtree::unsync::BBTreeMap;

use super::Lease::Struct as Lease;
