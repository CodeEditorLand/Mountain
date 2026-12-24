//! # LibraryMountain::RPC::Cocoon::CocoonService::Workspace: workspace handlers
//!
//! ## Legacy
//!
//! - Unreachable typed gRPC handler: `CocoonService` in `Vine.proto` exposes
//!   only the four generic RPCs (`ProcessMountainRequest`,
//!   `SendMountainNotification`, `CancelOperation` and
//!   `OpenChannelFromMountain`) and `CocoonService.rs` implements only those,
//!   so no live path calls this module. `ApplyEdit`, `OpenDocument`, `SaveAll`
//!   and `UpdateConfiguration` are retained as legacy reference only (their
//!   `//! ## Legacy` header keeps them out of `SkyChannels.ts` `EmittedFrom`);
//!   `UpdateWorkSpaceFolders` was removed with the other unreachable typed
//!   handlers.
//!
//! ## Contract
//!
//! - Declares the workspace handlers of `CocoonService`: `ApplyEdit`,
//!   `OpenDocument`, `SaveAll` and `UpdateConfiguration`.
//! - `MUST NOT` hold any executable definition in this file.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one workspace
//!   handler.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// ApplyEdit handler: applies a text edit to an open document.
pub mod ApplyEdit;

/// OpenDocument handler: opens a document in the workspace.
pub mod OpenDocument;

/// SaveAll handler: saves all open documents.
pub mod SaveAll;

/// UpdateConfiguration handler: applies configuration changes from the
/// extension host.
pub mod UpdateConfiguration;
