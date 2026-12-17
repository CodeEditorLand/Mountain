//! # Mountain::IPC::Common::MessageType: IPC message types
//!
//! ## What this is
//!
//! Core message structures for IPC between Wind and Mountain: `IPCMessage`
//! (generic envelope), `IPCCommand` (command request), `IPCResponse`
//! (success/error keyed by correlation id) and `MessagePriority`
//! (Low/Normal/High/Critical). Zero callers as of 2026-05-02; superseded by
//! the gRPC channel and direct Tauri events but kept for a future router.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own the
//!   structs.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod IPCCommand;

pub mod IPCMessage;

pub mod IPCResponse;

pub mod MessagePriority;
