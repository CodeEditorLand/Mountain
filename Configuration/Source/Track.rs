//! # Mountain::Track: central request dispatcher
//!
//! ## What this is
//!
//! Central request dispatcher routing commands from the Sky frontend and Cocoon
//! sidecar into strongly-typed `Action::Struct`s executed by the runtime; it
//! declares `FrontendCommand`, `SideCarRequest`, `UIRequest`, `Webview`,
//! `Effect`, `Predicate`, `Evaluation`, `Evaluate` and `Projection` (the
//! dispatch model derived from this dispatcher's own source). No `pub use`
//! re-exports: callers spell the full path, and the double-segment shape is
//! required by `tauri::generate_handler!` so it can find the `__cmd__<Name>`
//! companion in the same file.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own their
//!   handlers.
//! Schema index: this file declares its children and holds no definition of its
//! own.

// --- Sub-modules ---

/// Frontend command dispatch handling.
pub mod FrontendCommand;

/// Sidecar RPC request dispatch handling.
pub mod SideCarRequest;

/// UI request-response result handling.
pub mod UIRequest;

/// Webview message forwarding.
pub mod Webview;

/// Effect creation and routing.
#[macro_use]
pub mod Effect;

/// The predicate grammar a domain's `Matches` can state.
pub mod Predicate;

/// The three answers a predicate can give.
pub mod Evaluation;

/// One derived predicate against one method name.
pub mod Evaluate;

/// The dispatch model derived from this dispatcher's own source.
pub mod Projection;

// No `pub use` re-exports - callers spell the full path
// (`Track::UIRequest::ResolveUIRequest::ResolveUIRequest`, etc.). The
// double-segment shape is required by `tauri::generate_handler!` so the
// macro can find the `__cmd__<Name>` companion in the same file.
