//! # Mountain::RPC::CocoonService::GenericNotification::Commands
//!
//! ## What this is
//!
//! Declaration file for the `registerCommand`/`unregisterCommand`
//! notification handlers; it declares `RegisterCommand` and
//! `UnregisterCommand` and holds no definition of its own.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own
//!   registration.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod RegisterCommand;

pub mod UnregisterCommand;
