//! # LibraryMountain::Binary::IPC::Workspace::VineSubscribeCommand::VineSubscriberCount: active subscriber count
//!
//! ## Contract
//!
//! - `vine_subscriber_count() -> Result<usize, String>`: returns the active
//!   broadcast subscriber count.
//!
//! ## Limits
//!
//! - Never returns `Err`.
//! - `External contract:` the `#[tauri::command]` name is the wire name.

/// Diagnostic: how many active subscribers exist on the broadcast.
///
/// Useful from the frontend for verifying that prior subscriptions have not
/// leaked across reloads. Never returns `Err`.
#[tauri::command]
pub async fn vine_subscriber_count() -> Result<usize, String> {

	Ok(Vine::Client::Lifecycle::SubscriberCount::Fn())
}
