//! # LibraryMountain::Track::UIRequest: UI request result handler
//!
//! ## Contract
//!
//! - Declares `ResolveUIRequest`: the Tauri command handler
//!   `ResolveUIRequest(State<Arc<ApplicationState>>, String, Value) ->
//!   Result<(), String>` removes the pending request for `RequestID` and sends
//!   `Ok(Result)` on its oneshot.
//! - `MUST` keep the double-segment path
//!   `Track::UIRequest::ResolveUIRequest::ResolveUIRequest`:
//!   `tauri::generate_handler!` finds the `__cmd__ResolveUIRequest` companion
//!   beside the function, and the function name is the command wire name.
//! - Refuses a dropped receiver by returning `Err(String)` (mechanism:
//!   `Sender::send` error mapped into `Err`).
//! - Accepts an unknown or timed-out id: logs a warning and returns `Ok(())`
//!   (mechanism: `match` on `None`).
//!
//! ## Limits
//!
//! - Does not check whether a request id was already resolved beyond the
//!   `remove` result; a second call logs a warning and succeeds.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// The `ResolveUIRequest` Tauri command handler.
pub mod ResolveUIRequest;
