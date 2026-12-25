//! # LibraryMountain::Binary::Host::SingleInstance::Deliver: readiness-gated delivery
//!
//! ## Contract
//!
//! - `Submit::Fn(<Targets>)`: appends parsed file/URI targets to the
//!   process-wide pending queue. Safe before the Tauri app exists (startup
//!   argv, early forwarded argv).
//! - `RequestFocus::Fn()`: marks the primary's `main` window for reveal/focus
//!   on the next flusher tick (a second launch should raise the running window
//!   even when it carried no arguments).
//! - `Start::Fn(<AppHandle>, <ApplicationState>)`: starts the single background
//!   flusher once. The flusher waits until the lifecycle phase reaches `3`
//!   (Restored - Sky's workbench bridge is installed) and then emits each
//!   queued target through `DeepLink::Route::Fn`; it drains in batches so a
//!   burst of forwarded launches still lands in order. It also shows and
//!   focuses the `main` window once Restored when focus was requested.
//! - `MUST NOT` emit before Restored: `sky://editor/openDocument` and
//!   `sky://command/execute` are fire-and-forget and would be lost if the
//!   renderer had not installed its listeners yet.
//! - Refuses nothing: a failed emit is logged and the next target is tried.
//!
//! ## Limits
//!
//! - Polls the pending queue every 200 ms while idle and the phase every 100 ms
//!   while work is waiting; the cost is negligible for a desktop app and avoids
//!   a missed-notification race.
//! - A route with no `main` webview drains its targets after the phase fallback
//!   fires and logs emit failures; it does not open a window.
//! - Does not deduplicate targets.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Pending target queue cell.
pub mod Pending;

/// Flusher-started flag.
pub mod Started;

/// Focus-requested flag.
pub mod FocusPending;

/// Accessor for the pending-target queue.
pub mod Queue;

/// Queue targets for delivery.
pub mod Submit;

/// Request a show/focus of the main window.
pub mod RequestFocus;

/// Start the background flusher.
pub mod Start;
