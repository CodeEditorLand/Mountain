//! # LibraryMountain::IPC::TauriIPCServer::Server::TauriIPCServer::Dispatch::Batch: compressed-batch and pooled sends
//!
//! Router for batch and pooled dispatch methods; each child owns one method
//! group.

use super::super::*;

#[path = "SendCompressedBatch.rs"]
pub mod SendCompressedBatch;

#[path = "CompressedBatch.rs"]
pub mod CompressedBatch;

#[path = "SendWithPool.rs"]
pub mod SendWithPool;
