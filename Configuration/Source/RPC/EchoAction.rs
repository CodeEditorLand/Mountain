//! # LibraryMountain::RPC::EchoAction: extension-host submission gate
//!
//! ## Contract
//!
//! - Declares the extension-host submission gate: `EchoActionServer` (the
//!   scheduler gate), `ExtensionHostRegistry` (extension-to-host map),
//!   `ExtensionRouter` (host lookup) and `ResolveMethodPriority` (wire-method
//!   lane map).
//! - `MUST NOT` hold any executable definition in this file.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one EchoAction
//!   concern.
//!
//! Because: a `$activateByEvent("*")` fan-out must not starve interactive Wind
//! IPC.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Echo action server: submission gate that schedules extension host requests.
pub mod EchoActionServer;

/// Extension host registry: maps extension identifiers to host identifiers.
pub mod ExtensionHostRegistry;

/// Extension router: resolves the owning host for a given extension identifier.
pub mod ExtensionRouter;

/// Resolve method priority: maps gRPC wire method names to Echo scheduler
/// priority lanes.
pub mod ResolveMethodPriority;
