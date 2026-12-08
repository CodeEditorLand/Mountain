//! # IPC Message Types
//!
//! Core message structures used by every IPC channel between Wind and
//! Mountain.
//!
//! Layout (one export per file, file name = identity):
//! - `IPCMessage::Struct` - generic envelope with id, command, payload,
//!   timestamp, correlation id, priority.
//! - `IPCCommand::Struct` - command request with args and named params.
//! - `IPCResponse::Struct` - success/error response keyed by correlation id.
//! - `MessagePriority::Enum` - Low / Normal / High / Critical.
//!
//! ## Status
//!
//! Zero callers as of 2026-05-02. Used to be the planned shape
//! for the Tauri-IPC envelope; superseded by the gRPC channel and
//! direct Tauri events. Kept in place so a future router can adopt it
//! without re-deriving fields.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod IPCCommand;

pub mod IPCMessage;

pub mod IPCResponse;

pub mod MessagePriority;
