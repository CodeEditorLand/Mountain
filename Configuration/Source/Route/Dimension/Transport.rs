//! # LibraryMountain::Route::Dimension::Transport: renderer-to-main transport
//!
//! ## Contract
//!
//! - `Enum` lists the transport dimension values (`ServerWS`, `TauriIPC`,
//!   `TauriChannel`, `TauriEvents`, `WebSocketDirect`, `VinegRPC`,
//!   `VinegRPCWeb`, `ElectronIPC`, `None`).
//! - `As_Str::Fn(Value)` returns the env spelling; `From_Str::Fn(Text)` parses
//!   it.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own the enum and its
//!   spelling helpers.

pub mod As_Str;

pub mod Enum;

pub mod From_Str;
