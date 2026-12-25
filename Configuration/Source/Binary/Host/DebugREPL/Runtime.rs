//! # LibraryMountain::Binary::Host::DebugREPL::Runtime: watcher ring and REPL server
//!
//! Router for the watcher ring, the request/reply protocol, the captured
//! Tauri handles, the alert ledger, the eval callback slots and the REPL
//! form answerer; each child owns one leaf.

/// Watcher ring accessor.
#[path = "Buffer.rs"]
pub mod Buffer;

/// Watcher ring capacity.
#[path = "Capacity.rs"]
pub mod Capacity;

/// Record one watcher line.
#[path = "Watch.rs"]
pub mod Watch;

/// Wire reply formatting (`ok <json>`, `err <json>`, `refused:`).
#[path = "Reply.rs"]
pub mod Reply;

/// Request line parser (plain `form arg...` and JSON `{form,...}`).
#[path = "Request.rs"]
pub mod Request;

/// Captured `AppHandle` and managed state/runtime accessors.
#[path = "Handles.rs"]
pub mod Handles;

/// Bounded alert ledger for `alert` / `alerts` / `last-alert`.
#[path = "Alerts.rs"]
pub mod Alerts;

/// Pending `eval` results posted back by the WebView.
#[path = "Callbacks.rs"]
pub mod Callbacks;

/// Decode an eval result envelope shared by both result transports.
#[path = "Outcome.rs"]
pub mod Outcome;

/// CSP-safe eval result relay Tauri command (`DebugREPLResult`).
#[path = "ResultCommand.rs"]
pub mod ResultCommand;

/// Localhost HTTP callback endpoint for `eval` results.
#[path = "Http.rs"]
pub mod Http;

/// Structured control-plane forms (`help`, `call`, `alert`, `eval`, ...).
#[path = "Forms.rs"]
pub mod Forms;

/// Answer one REPL request line.
#[path = "Answer.rs"]
pub mod Answer;

/// Serve one client connection.
#[path = "Serve.rs"]
pub mod Serve;

/// Start the local debug REPL.
#[path = "Install.rs"]
pub mod Install;
