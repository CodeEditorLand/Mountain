//! # LibraryMountain::Binary::IPC::Workspace::VineSubscribeCommand: Vine notification IPC commands
//!
//! ## Contract
//!
//! - `VineSubscribeNotifications::vine_subscribe_notifications(Channel<NotificationFramePayload::VineSubscribeCommandNotificationFramePayload>) ->
//!   Result<usize, String>`: returns a fresh broadcast subscription, spawns a
//!   drain task onto the Tauri channel and returns the post-subscribe
//!   subscriber count.
//! - `VineSubscriberCount::vine_subscriber_count() -> Result<usize, String>`:
//!   returns the active broadcast subscriber count.
//! - `MUST NOT` block the Vine producer: a slow subscriber drops the oldest
//!   frames (capacity 4096) and reports the gap via `ReportNotificationLag`.
//!
//! ## Limits
//!
//! - Never returns `Err`: both commands always return `Ok`.
//! - A closed channel ends the drain task; frames published before subscribe
//!   are not replayed.
//! - `External contract:` the `#[tauri::command]` names are the wire names.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Webview-facing notification frame payload.
pub mod NotificationFramePayload;

/// Subscribe to the Vine notification broadcast.
pub mod VineSubscribeNotifications;

/// Diagnostic subscriber count.
pub mod VineSubscriberCount;
