//! # LibraryMountain::IPC::TauriIPCServer::Server::TauriIPCServer::Dispatch::Security: secure sends and permission-bearing messages
//!
//! Router for secure dispatch methods; each child owns one method group.

use super::super::*;

#[path = "SendSecure.rs"]
pub mod SendSecure;

#[path = "SecureMessage.rs"]
pub mod SecureMessage;

#[path = "MessageWithPermissions.rs"]
pub mod MessageWithPermissions;
