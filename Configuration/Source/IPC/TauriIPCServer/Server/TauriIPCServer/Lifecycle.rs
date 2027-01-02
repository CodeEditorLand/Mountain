//! # LibraryMountain::IPC::TauriIPCServer::Server::TauriIPCServer::Lifecycle: server creation, connection, queue-processing and disposal lifecycle

pub mod New;

pub mod Initialize;

pub mod SendConnectionStatus;

pub mod EmitMessage;

pub mod ProcessMessageQueue;

pub mod GetConnectionStatus;

pub mod GetQueueSize;

pub mod Dispose;

use super::*;
