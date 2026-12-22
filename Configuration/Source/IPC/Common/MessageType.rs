//! # LibraryMountain::IPC::Common::MessageType: IPC message types
//!
//! ## Contract
//!
//! - Declares the core message structures for IPC between Wind and Mountain:
//!   `IPCMessage` (generic envelope), `IPCCommand` (command request),
//!   `IPCResponse` (success/error keyed by correlation id) and
//!   `MessagePriority` (Low/Normal/High/Critical).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own the structs.
//! - No consumer outside `IPC::Common` today; the live paths use the gRPC
//!   channel and direct Tauri events.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod IPCCommand;

pub mod IPCMessage;

pub mod IPCResponse;

pub mod MessagePriority;
