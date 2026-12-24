//! # CreateEffectForRequest::MainThread::Families::MainThreadServices::Support: shared service helpers
//!
//! ## Contract
//!
//! - Declares the helper categories used by `CreateEffect` and the service
//!   entry points: `Power` (OS power probes, snapshot, monitor, suspend/resume
//!   notification and the speed-limit sender), `ProfileContent` (profile
//!   content handler senders), `LinkPresentation` (provider-handle lookup and
//!   ext-host watcher sends), `Uri` (URI readers and URI-opener
//!   normalization/mirroring), `CustomEditor` (relay argument readers),
//!   `DocumentDiff` (bounded line diff helpers) and `Mcp` (stored MCP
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
pub mod Power;

/// Profile content handler senders.
pub mod ProfileContent;

/// Link-presentation provider lookup and watcher sends.
pub mod LinkPresentation;

/// URI and URI-opener helpers.
pub mod Uri;

/// Custom-editor relay argument readers.
pub mod CustomEditor;

/// Document diff helpers.
pub mod DocumentDiff;

/// Stored MCP definition snapshot.
pub mod Mcp;
