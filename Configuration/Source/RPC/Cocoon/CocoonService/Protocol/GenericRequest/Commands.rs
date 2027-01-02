//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericRequest::Commands: declares `Execute`, `ExecuteCommand`, `GetCommands`, `RegisterCommand` and `UnregisterCommand`
//!
//! ## Contract
//!
//! - Declares `Execute`, `ExecuteCommand`, `GetCommands`, `RegisterCommand` and
//!   `UnregisterCommand`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Execute`, `ExecuteCommand`,
//!   `GetCommands`, `RegisterCommand` and `UnregisterCommand` own execution.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Execute;

pub mod ExecuteCommand;

pub mod GetCommands;

pub mod RegisterCommand;

pub mod UnregisterCommand;
