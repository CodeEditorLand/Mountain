//! # LibraryMountain::IPC::StatusReporter::Reporter::Set::Server: attach server
//!
//! ## Contract
//!
//! - `Fn(&mut Struct, Arc<TauriIPCServer>)`: stores the server handle in
//!   `ipc_server` as `Some(Server)`.
//! - `MUST` keep one server handle in the `ipc_server` field (mechanism:
//!   `Option<Arc<TauriIPCServer>>`).
//!
//! ## Limits
//!
//! - A later call replaces the earlier handle; it does not dispose the old
//!   server or initialise the new one.
//! - Until it is called, `Reporter::Generate::Report` answers `IPC Server not
//!   set`.

/// Attaches the IPC server handle the reporter reads from.
pub(crate) fn Fn(
	Reporter:&mut Struct,

	Server:Arc<crate::IPC::TauriIPCServer::Server::TauriIPCServer::ServerTauriIPCServer>,
) {

	Reporter.ipc_server = Some(Server);
}

use std::sync::Arc;

use crate::IPC::StatusReporter::Reporter::StatusReporterReporter;
