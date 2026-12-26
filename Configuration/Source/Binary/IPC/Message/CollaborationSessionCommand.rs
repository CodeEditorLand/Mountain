//! # LibraryMountain::Binary::IPC::Message::CollaborationSessionCommand: collaboration session commands
//!
//! ## Contract
//!
//! - `MountainCreateCollaborationSession::MountainCreateCollaborationSession(app_handle, session_data) ->
//!   Result<Value, String>`: reads string `session_id` from `session_data`,
//!   reads the optional `permissions` object (`can_edit`/`canEdit`,
//!   `can_view`/`canView`, `can_comment`/`canComment`,
//!   `can_share`/`canShare`; each defaults to `true`), creates a session with
//!   those permissions and returns `{ "sessionId": <id> }`.
//! - `MountainGetCollaborationSessions::MountainGetCollaborationSessions(app_handle) -> Result<Value, String>`:
//!   serialises the existing session list.
//! - Refuses a missing or non-string `session_id` with `"Missing or invalid
//!   session_id in session_data"` (mechanism: `Require`); creation and
//!   serialisation failures return error strings (mechanism: `Result`, `M!`).
//!
//! ## Limits
//!
//! - Missing or non-boolean flags default to `true`; a non-object `permissions`
//!   value grants all four permissions.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Creates a collaboration session.
pub mod MountainCreateCollaborationSession;

/// Lists existing collaboration sessions.
pub mod MountainGetCollaborationSessions;
