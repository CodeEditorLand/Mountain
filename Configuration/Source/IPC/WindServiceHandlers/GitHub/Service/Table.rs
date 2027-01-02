//! # LibraryMountain::IPC::WindServiceHandlers::GitHub::Service::Table: process-wide lease table and pending cancellation flags
//!
//! ## Contract
//!
//! - MUST declare the children listed below; each child owns the lease row,
//!   the table state, the lazy state cell or the lock.
//! - One process-wide `ServiceState` holds the lease table keyed by the
//!   caller-generated `clientId` and the pending-request cancellation flags
//!   keyed by `{clientId}|{requestId}`.
//!
//! ## Limits
//!
//! - Leases and pending cancellation flags are process-wide; there is no
//!   per-connection isolation because Mountain has no shared-process
//!   connection context.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Lease;

pub mod ServiceState;

pub mod State;

pub mod Locked;
