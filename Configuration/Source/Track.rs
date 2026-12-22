//! # LibraryMountain::Track: central request dispatcher
//!
//! ## Contract
//!
//! - Declares the dispatch children `FrontendCommand`, `SideCarRequest`,
//!   `UIRequest`, `Webview`, `Effect`, `Predicate`, `Evaluation`, `Evaluate`
//!   and `Projection`.
//! - `MUST NOT` re-export child items: callers spell the full path, and the
//!   double-segment shape is required by `tauri::generate_handler!` so it can
//!   find the `__cmd__<Name>` companion in the same file.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own their handlers.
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
