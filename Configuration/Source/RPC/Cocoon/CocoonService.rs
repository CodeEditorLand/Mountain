//! # LibraryMountain::RPC::Cocoon::CocoonService: tonic extension-host service
//!
//! ## Contract
//!
//! - `CocoonCocoonService` implements the
//!   `Vine.Generated::cocoon_service_server::CocoonService` trait (in
//!   `ImplCocoonService`), which `Vine.proto` declares with exactly four RPCs:
//!   `open_channel_from_mountain`, `process_mountain_request`,
//!   `send_mountain_notification` and `cancel_operation`.
//! - `open_channel_from_mountain` opens the bidirectional `Envelope` stream: it
//!   supersedes every existing `CHANNEL_REGISTRY::Const` entry, stores the new
//!   outbound sender and starts `Protocol::SpawnChannelReadPump::Fn`.
//! - `process_mountain_request` delegates to
//!   `Protocol::GenericRequest::Dispatcher::Fn`; `send_mountain_notification`
//!   delegates to `Protocol::GenericNotification::Dispatcher::Fn`;
//!   `cancel_operation` delegates to
//!   `Handler::Initialization::CancelOperation::Fn`.
//! - `New::Fn(<Environment>) -> Self` (`Struct::new`) creates the service with
//!   an empty operation registry.
//! - `RegisterOperation::Fn(<request_id>) -> CancellationToken` and
//!   `UnregisterOperation::Fn(<request_id>)`: track and release cancellable
//!   operations by id.
//! - `RegisterProviderWithOptions::Fn` persists a language-feature provider
//!   registration with its options; `URIToPath::Fn` converts a `file://` URI or
//!   bare absolute path to a filesystem path.
//! - `MUST` supersede every existing `CHANNEL_REGISTRY::Const` entry when a new
//!   `open_channel_from_mountain` stream opens.
//! - Refuses virtual (`untitled:`, `output:`, `vscode-*:`, `extension*:`) and
//!   unknown URI schemes in `URIToPath::Fn` by returning `None` (mechanism:
//!   `Option`).
//!
//! ## Typed handler families
//!
//! - `Vine.proto` pruned every per-method typed RPC once the generated
//!   `MainContext` table covered the surfaces; only the four generic RPCs above
//!   remain. The unreachable typed handler modules were deleted with their
//!   module declarations; only the two live typed handler modules below remain.
//! - The only typed handlers with a live caller are
//!   `Handler::Live::Initialization::CancelOperation` (the `cancel_operation`
//!   RPC) and `Handler::Live::Terminal::ResizeTerminal` (called through
//!   `Protocol::GenericNotification::TerminalResize` for the `terminal.resize`
//!   notification).
//!
//! ## Limits
//!
//! - Does not implement typed RPC behavior itself; the four trait methods
//!   delegate to the generic dispatchers, the read pump and `CancelOperation`.
//! - Cancellation only covers operations registered through the generic request
//!   path; the two live typed handlers are the only typed handler modules.
//! - Does not keep stale channel senders across a Cocoon reconnect; a new
//!   stream drops them, so in-flight responses to the old stream are lost.
//!
//! Cohesive mechanism: `CocoonCocoonService`, its helpers, the channel registry and the
//! `CocoonService` trait implementation share one operation/channel state and
//! call each other.

/// Generic protocol modules: request/notification dispatchers and the read
/// pump.
pub mod Protocol;

/// Typed handler families: live handlers.
pub mod Handler;

/// Monotonic counter for outbound channel slots in `CHANNEL_REGISTRY::Const`.
pub(crate) mod NextChannelID;

/// Process-wide map from channel_id to outbound `Envelope` sender.
pub(crate) mod CHANNEL_REGISTRY;

/// Service constructor, operation registry helpers, provider registration,
/// URI-to-path conversion and the `CocoonService` trait implementation.
pub mod Method;

/// Implementation of the `CocoonService` gRPC server.
///
/// Dispatches all incoming requests from the Cocoon extension host sidecar
/// to the appropriate Mountain services.
#[derive(Clone)]
pub struct CocoonCocoonService {

	/// Environment - Mountain environment providing access to all services.
	Environment:Arc<MountainEnvironment>,

	/// ActiveOperations - Registry of active operations keyed by request ID,
	/// each with a cancellation token for operation cancellation.
	ActiveOperations:Arc<BBTreeMap<u64, CancellationToken>>,
}

use std::sync::Arc;

use bbtree::BBTreeMap;

use tokio_util::sync::CancellationToken;

pub use Protocol::*;

pub use Handler::*;

use crate::Environment::MountainEnvironment::MountainEnvironment;
