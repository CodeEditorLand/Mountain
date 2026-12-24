//! # LibraryMountain::IPC::TauriIPCServer::Server::TauriIPCServer::Dispatch::Messaging: core send/listen dispatch
//!
//! Router for the core dispatch methods; each child owns one method group.

use super::super::*;

#[path = "Send.rs"]
pub mod Send;

#[path = "On.rs"]
pub mod On;

#[path = "Off.rs"]
pub mod Off;

#[path = "IncomingMessage.rs"]
pub mod IncomingMessage;

#[path = "GetConnectionStats.rs"]
pub mod GetConnectionStats;
