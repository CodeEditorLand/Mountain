//! # LibraryMountain::Vine::Server::MountainVinegRPCService::MountainVinegRPCService: service state
//!
//! ## Contract
//!
//! - `MountainVinegRPCServiceMountainVinegRPCService`: implementation of the
//!   `MountainService` gRPC service; handles incoming RPC calls from the Cocoon
//!   sidecar, validating requests, dispatching to handlers and returning
//!   responses in the expected gRPC format.
//!
//! ## Limits
//!
//! - Holds the host handle, shared runtime and active-operation cancellation
//!   map only.

pub mod Impl;

pub mod Lifecycle;

pub mod Operations;

pub mod Response;

/// Implementation of the `MountainService` gRPC service.
/// Handles all incoming RPC calls from the Cocoon sidecar, validating
/// requests, dispatching to appropriate handlers, and returning responses
/// in the expected gRPC format.
#[derive(Clone)]
pub struct MountainVinegRPCServiceMountainVinegRPCService {
	/// Tauri application handle for VS Code integration
	ApplicationHandle: AppHandle,

	/// Application runtime containing core dependencies
	RunTime: Arc<ApplicationRunTime>,

	/// Registry of active operations with their cancellation tokens, keyed
	/// by the wire `RequestIdentifier`. `process_cocoon_request` registers
	/// every validated request that reaches dispatch and unregisters it on
	/// all exit paths, so the map stays bounded by in-flight requests;
	/// `cancel_operation` fires the token.
	ActiveOperations: Arc<BBTreeMap<u64, tokio_util::sync::CancellationToken>>,
}

use std::sync::Arc;

use bbtree::BBTreeMap;
use tauri::AppHandle;

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;
