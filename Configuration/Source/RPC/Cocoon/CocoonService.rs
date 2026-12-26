//! # LibraryMountain::RPC::Cocoon::CocoonService: tonic extension-host service
//!
//! ## Contract
//!
//! - `Struct` implements the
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
//! ## Legacy typed handler families
//!
//! - `Vine.proto` pruned every per-method typed RPC once the generated
//!   `MainContext` table covered the surfaces; only the four generic RPCs above
//!   remain. The unreachable typed handlers were removed; the legacy domain
//!   modules still declared below are retained only because checked-in tests or
//!   generated tables name their files (`ReverseRoutes.ts`, the Track `Stat`
//!   derivation, `EditorBridge.test.ts` and the VSCodeAPI `EVIDENCE` rows);
//!   their `//! ## Legacy` header excludes them from `SkyChannels.ts`
//!   `EmittedFrom` provenance and from the `SendUserInterfaceRequest` scan:
//!   `Handler::Legacy::Auth::GetAuthenticationSession`,
//!   `Handler::Legacy::Debug`, `Handler::Legacy::FileSystem::Stat`,
//!   `Handler::Legacy::Output`,
//!   `Handler::Legacy::SCM::{RegisterSCMProvider,UpdateSCMGroup}`,
//!   `Handler::Legacy::Task::{ExecuteTask,TerminateTask}`,
//!   `Handler::Legacy::Terminal::{AcceptTerminalClosed,AcceptTerminalOpened,
//!   AcceptTerminalProcessData,AcceptTerminalProcessID}`,
//!   `Handler::Legacy::TreeView::EnqueueTreeViewEmit`, the
//!   `Handler::Live::Window` handlers except `ShowInputBox`/`ShowQuickPick`,
//!   and `Handler::Legacy::Workspace` except `UpdateWorkSpaceFolders`.
//! - The only typed handlers with a live caller are
//!   `Handler::Live::Initialization::CancelOperation` (the `cancel_operation`
//!   RPC) and `Handler::Live::Terminal::ResizeTerminal` (called through
//!   `Protocol::GenericNotification::TerminalResize` for the `terminal.resize`
//!   notification).
//! - `SkyChannels.ts` `EmittedFrom` no longer lists the legacy files: the
//!   `Derive::SkyChannel` extractor skips `//! ## Legacy` modules. The dead
//!   `sky://task/execute` and `sky://task/terminate` channels were removed from
//!   the `SkyEvent` table, the Sky listeners and the generated mirrors; every
//!   remaining catalog row has a live emitter.
//!
//! ## Limits
//!
//! - Does not implement typed RPC behavior itself; the four trait methods
//!   delegate to the generic dispatchers, the read pump and `CancelOperation`.
//! - Cancellation only covers operations registered through the generic request
//!   path; the retained legacy typed handlers are unreachable and their proto
//!   requests carry no request id.
//! - Does not keep stale channel senders across a Cocoon reconnect; a new
//!   stream drops them, so in-flight responses to the old stream are lost.
//!
//! Cohesive mechanism: `Struct`, its helpers, the channel registry and the
//! `CocoonService` trait implementation share one operation/channel state and
//! call each other.

/// Generic protocol modules: request/notification dispatchers and the read
/// pump.
pub mod Protocol;

/// Typed handler families: legacy and live handlers.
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
pub struct Struct {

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
