//! # LibraryMountain::IPC::ReactorDomainCommands::Dispatch::Try: decode-and-dispatch fast path
//!
//! ## Contract
//!
//! - `Fn(wire, arguments)` is `TryWithPlan::Fn(wire, arguments,
//!   Plan::Current::Fn())`:
//!   - a wire whose capability resolves to `Route::Native` and whose descriptor
//!     `context` need is `Detached`, with valid arguments ->
//!     `Some(dispatch(command).await)`;
//!   - a wire whose capability resolves to `Route::Native` but whose descriptor
//!     `context` need is `Runtime`, `ApplicationHandle` or `RuntimeAndHandle`
//!     -> `None` because this context-free entry carries no runtime or handle;
//!     the caller keeps the legacy dispatcher and
//!     `Dispatch::TryWithContext::Fn` with an
//!     `ExecutionContext::Struct::Create` context is the native entry;
//!   - a wire whose capability is missing and declares `Fallback::Legacy` ->
//!     `None` so the caller keeps the existing legacy path;
//!   - a wire whose capability is missing and declares `Fallback::Unavailable`
//!     -> `Some(Err(..))` with a structured message naming the wire and
//!     capability;
//!   - an unsupported wire -> `None`;
//!   - decode/validation failure -> `Some(Err(error))` without dispatching.
//!
//! ## Limits
//!
//! - A malformed request for a `Route::Native` wire with a satisfied context is
//!   answered with `Some(Err(..))` and never falls through to a second handler.
//! - The runtime-free rows (`configuration:onDidChange`, `environment:get`,
//!   `search:clearCache`, `search:onDidChangeResult`, `storage:close`,
//!   `storage:logStorage`, `storage:onDidChangeItems`,
//!   `workspaces:getRecentlyOpened`, the six `process:*` reads,
//!   `window:getActiveWindowCount` and the eleven detached `localPty:*` reads
//!   and acks) run in detached mode; every runtime-dependent or handle-only row
//!   (including the 17 `localPty:*` / `terminal:*` rows, the 13 output,
//!   notification, progress and `window:setTitle` rows and the 13 native
//!   commands/debug/SCM/theme/working-copy rows) returns `None` here and stays
//!   on the default dispatcher. `Dispatch::TryWithContext::Fn` accepts the
//!   typed `ExecutionContext` that a production `MountainIPCInvoke` hook
//!   threads through.
//! - When a capability is missing and its fallback is `Legacy`, `None` is
//!   returned before decoding, so a missing implementation can never run the
//!   native handler.

/// Attempts the descriptor-backed dispatch for `Wire` under the default plan.
pub async fn Fn(
	Wire:&str,

	Arguments:&[Value],
) -> Option<Result<Value, String>> {

	TryWithPlan::Fn(Wire, Arguments, Current::Fn()).await
}

use serde_json::Value;

use super::{super::Plan::Current, TryWithPlan};
