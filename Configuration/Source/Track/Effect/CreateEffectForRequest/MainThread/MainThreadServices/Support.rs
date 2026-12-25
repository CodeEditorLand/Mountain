//! # CreateEffectForRequest::MainThread::Families::MainThreadServices::Support: shared service helpers
//!
//! ## Contract
//!
//! - Declares the helper categories used by `CreateEffect` and the service
//!   entry points: `Power` (OS power probes, snapshot, monitor, suspend/resume
//!   notification and the speed-limit sender), `ProfileContent` (profile
//!   content handler senders), `LinkPresentation` (provider-handle lookup and
//!   ext-host watcher sends), `URI` (URI readers and URI-opener
//!   normalization/mirroring), `CustomEditor` (relay argument readers),
//!   `DocumentDiff` (bounded line diff helpers) and `MCP` (stored MCP
//!   definition snapshot).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each helper.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Power probes, snapshot, monitor, suspend/resume notification and
/// speed-limit sender.
#[path = "Support/Power.rs"]
pub mod Power;

/// Profile content handler senders.
#[path = "Support/ProfileContent.rs"]
pub mod ProfileContent;

/// Link-presentation provider lookup and watcher sends.
#[path = "Support/LinkPresentation.rs"]
pub mod LinkPresentation;

/// URI and URI-opener helpers.
#[path = "Support/URI.rs"]
pub mod URI;

/// Custom-editor relay argument readers.
#[path = "Support/CustomEditor.rs"]
pub mod CustomEditor;

/// Document diff helpers.
#[path = "Support/DocumentDiff.rs"]
pub mod DocumentDiff;

/// Stored MCP definition snapshot.
#[path = "Support/MCP.rs"]
pub mod MCP;
