//! # Reporter::Set::Server: attach the IPC server handle
//!
//! ## What this is
//!
//! Stores the `TauriIPCServer` the reports and health checks read from. Until
//! it is set, `Reporter::Generate::Report` answers `IPC Server not set`.
//!
//! ## What it refuses
//!
//! - A second handle: one field holds it, one setter writes it.

use std::sync::Arc;

use crate::IPC::StatusReporter::Reporter::Struct;

pub(crate) fn Fn(
	Reporter:&mut Struct,

	Server:Arc<crate::IPC::TauriIPCServer_Old::TauriIPCServer>,
) {
	Reporter.ipc_server = Some(Server);
}
