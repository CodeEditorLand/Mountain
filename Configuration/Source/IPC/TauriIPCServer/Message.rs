//! # LibraryMountain::IPC::TauriIPCServer::Message: message-envelope helpers
//!
//! Router for the message-envelope helpers; each child owns one item or
//! operation.

#[path = "DecryptMessage.rs"]
pub mod DecryptMessage;

#[path = "Dispose.rs"]
pub mod Dispose;

#[path = "InitializeDefaults.rs"]
pub mod InitializeDefaults;

#[path = "ProcessMessageQueue.rs"]
pub mod ProcessMessageQueue;

#[path = "SendMessage.rs"]
pub mod SendMessage;

#[path = "StartHealthMonitoring.rs"]
pub mod StartHealthMonitoring;

#[path = "ValidatePermission.rs"]
pub mod ValidatePermission;
