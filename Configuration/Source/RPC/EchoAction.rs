//! # Mountain::RPC::EchoAction: extension-host submission gate
//!
//! ## What this is
//!
//! Extension-host → Mountain submission gate: `EchoActionServer` wraps every
//! inbound `MountainService` gRPC call in an Echo work-stealing task tagged
//! with a per-method priority lane (read/write file → High, search/git → Low,
//! default → Normal) so a `$activateByEvent("*")` fan-out cannot starve
//! interactive Wind IPC. It declares `EchoActionServer`,
//! `ExtensionHostRegistry`, `ExtensionRouter` and `ResolveMethodPriority`.
//!
//! ## What it refuses
//!
//! - Unprioritised submissions: every method maps to a lane.
//! Schema index: this file declares its children and holds no definition of its
//! own.
/// Echo action server: singleton submission gate that dispatches extension host
/// requests.
pub mod EchoActionServer;

/// Extension host registry: maps extension identifiers to host identifiers.
pub mod ExtensionHostRegistry;

/// Extension router: resolves the owning host for a given extension identifier.
pub mod ExtensionRouter;

/// Resolve method priority: maps gRPC wire method names to Echo scheduler
/// priority lanes.
pub mod ResolveMethodPriority;
