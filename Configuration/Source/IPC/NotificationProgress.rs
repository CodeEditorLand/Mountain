//! # LibraryMountain::IPC::NotificationProgress: opt-in notification/progress state actor
//!
//! ## Contract
//!
//! - Compiled only with the `ReactorNotificationProgress` Cargo feature.
//! - `Begin`, `Update` and `End` are the handler-facing facade used by
//!   `WindServiceHandlers::Editor::UI::Notification::*`: each returns `true`
//!   when the actor owns the renderer emission for that command (including
//!   `Deduped` updates, which are intentionally suppressed) and `false` when
//!   the command must take the legacy inline `LogSkyEmit` path (`Passthrough`
//!   for unknown ids or a closed/unavailable actor).
//! - `Snapshot_Status` returns the latest immutable actor status snapshot for
//!   observation and tests.
//! - Wire payloads and channel names are unchanged from the legacy handlers:
//!   begin `{ cancellable, id, title }`, update `{ id, increment, message }`,
//!   end `{ id }` on `sky://notification/progress-begin|update|end`.
//!
//! ## Limits
//!
//! - Only the `notification:*Progress` channel family is routed through the
//!   actor; the `progress:begin|report|end` (`sky://progress/*`) handlers keep
//!   their legacy direct emit path.
//! - The actor is an in-process owner; it does not persist progress state or
//!   send extension-host cancel notifications.
//!
//! The handler-facing facade functions live here; the child modules own the
//! actor, its typed protocol and its tests.

/// Single-owner notification/progress actor.
#[path = "NotificationProgress/Actor.rs"]
pub mod Actor;

/// Typed commands accepted by the actor.
#[path = "NotificationProgress/Command.rs"]
pub mod Command;

/// Bounds and coalescing policy.
#[path = "NotificationProgress/Config.rs"]
pub mod Config;

/// Typed events emitted by the actor.
#[path = "NotificationProgress/Event.rs"]
pub mod Event;

/// Cloneable handle and lazy-start facade.
#[path = "NotificationProgress/Handle.rs"]
pub mod Handle;

/// Typed outcomes returned by actor commands.
#[path = "NotificationProgress/Outcome.rs"]
pub mod Outcome;

/// Immutable status snapshot and bounded history.
#[path = "NotificationProgress/Status.rs"]
pub mod Status;

#[cfg(test)]
#[path = "NotificationProgress/Test.rs"]
mod Tests;

/// Starts one notification progress item; `true` when the actor emitted the
/// begin event, `false` when the caller must emit inline.
pub async fn Begin(
	ApplicationHandle: &AppHandle,

	ID: String,

	Title: String,

	Cancellable: bool,
) -> bool {
	matches!(
		ActorHandle::Global(ApplicationHandle)
			.Begin(ID, Title, Cancellable)
			.await,
		Some(Outcome::BeginOutcome::Started { .. })
			| Some(Outcome::BeginOutcome::Restarted { .. })
	)
}

/// Reports progress for one notification progress item; `true` when the actor
/// owns the outcome (queued, merged or intentionally deduplicated) and the
/// caller must not emit inline.
pub async fn Update(
	ApplicationHandle: &AppHandle,

	ID: String,

	Message: String,

	Increment: f64,
) -> bool {
	matches!(
		ActorHandle::Global(ApplicationHandle)
			.Update(ID, Message, Increment)
			.await,
		Some(Outcome::UpdateOutcome::Queued { .. })
			| Some(Outcome::UpdateOutcome::Merged { .. })
			| Some(Outcome::UpdateOutcome::Deduped { .. })
	)
}

/// Ends one notification progress item; `true` when the actor emitted the
/// pending update and/or end event and the caller must not emit inline.
pub async fn End(ApplicationHandle: &AppHandle, ID: String) -> bool {
	matches!(
		ActorHandle::Global(ApplicationHandle).End(ID).await,
		Some(Outcome::EndOutcome::Ended { .. })
	)
}

/// Latest immutable notification/progress actor status snapshot.
pub fn Snapshot_Status(ApplicationHandle: &AppHandle) -> Arc<Status::Status> {
	ActorHandle::Global(ApplicationHandle).Snapshot_Status()
}

use std::sync::Arc;

use tauri::AppHandle;

use self::Handle::Handle as ActorHandle;
