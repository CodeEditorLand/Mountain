//! # LibraryMountain::RPC::Service::EchoAction: wire-method priority lanes
//!
//! ## Contract
//!
//! - Declares `ResolveMethodPriority`: the wire-method lane table consumed by
//!   `Lower::Protocol::Source::Priority`.
//! - `MUST NOT` hold any executable definition in this file.
//!
//! ## Limits
//!
//! - The former `EchoActionServer` (scheduler submission gate),
//!   `ExtensionHostRegistry` (extension-to-host map) and `ExtensionRouter`
//!   (host lookup) modules were dead code: no caller in Mountain constructed
//!   the gate, recorded a mapping or consulted `HostFor`. They were removed
//!   rather than left as a second, unpopulated extension-host registry beside
//!   `ApplicationState.Feature.MainThread.Services`. `ResolveMethodPriority`
//!   stays because the Lower protocol reader parses its `match Method` arms.
//!
//! Because: a `$activateByEvent("*")` fan-out must not starve interactive Wind
//! IPC.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Resolve method priority: maps gRPC wire method names to Echo scheduler
/// priority lanes.
pub mod ResolveMethodPriority;
