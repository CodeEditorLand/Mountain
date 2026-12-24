//! # LibraryMountain::Binary::IPC::Message::CollaborationSessionCommand: collaboration session commands
//!
//! ## Contract
//!
//! - `MountainCreateCollaborationSession::MountainCreateCollaborationSession(app_handle, session_data) ->
//!   Result<Value, String>`: reads string `session_id` from `session_data`,
//!   creates a session with edit/view/comment/share permissions and returns `{
//!   "sessionId": <id> }`.
//! - `MountainGetCollaborationSessions::MountainGetCollaborationSessions(app_handle) -> Result<Value, String>`:
//!   serialises the existing session list.
//! - Refuses a missing or non-string `session_id` with `"Missing or invalid
//!   session_id in session_data"` (mechanism: `Require`); creation and
//!   serialisation failures return error strings (mechanism: `Result`, `M!`).
//!
//! ## Limits
//!
//! - Always grants all four default permissions; custom permission sets are not
//!   accepted from `session_data`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Creates a collaboration session.
pub mod MountainCreateCollaborationSession;

/// Lists existing collaboration sessions.
pub mod MountainGetCollaborationSessions;
