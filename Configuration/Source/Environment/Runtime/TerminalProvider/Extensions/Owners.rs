//! # LibraryMountain::Environment::Runtime::TerminalProvider::Extensions::Owners: ext-host terminal owner map
//!
//! Router for the ext-host terminal owner map and its helpers; each child owns
//! one item or operation.

#[path = "ExtHostTerminalOwnerMap.rs"]
pub mod ExtHostTerminalOwnerMap;

#[path = "ClearExtHostTerminals.rs"]
pub mod ClearExtHostTerminals;

#[path = "ExtHostTerminalOwners.rs"]
pub mod ExtHostTerminalOwners;

#[path = "HostIDForExtHostTerminal.rs"]
pub mod HostIDForExtHostTerminal;

#[path = "RememberExtHostTerminal.rs"]
pub mod RememberExtHostTerminal;
