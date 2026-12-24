//! # LibraryMountain::Environment::Runtime::TerminalProvider::Extensions::Terminals: extension terminal types and helpers
//!
//! Router for the extension-terminal type, map, registry and ownership helpers;
//! each child owns one item or operation.

#[path = "ExtensionTerminal.rs"]
pub mod ExtensionTerminal;

#[path = "ExtensionTerminals.rs"]
pub mod ExtensionTerminals;

#[path = "ExtensionTerminalMap.rs"]
pub mod ExtensionTerminalMap;

#[path = "IsExtensionTerminal.rs"]
pub mod IsExtensionTerminal;

#[path = "ForgetExtHostTerminal.rs"]
pub mod ForgetExtHostTerminal;

#[path = "RemoveExtensionTerminal.rs"]
pub mod RemoveExtensionTerminal;
