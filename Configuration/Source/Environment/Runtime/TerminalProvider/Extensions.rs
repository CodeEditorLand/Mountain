//! # LibraryMountain::Environment::Runtime::TerminalProvider::Extensions: extension terminal leaves
//!
//! ## Categories
//!
//! - `Terminals` groups the extension-terminal type, map, registry and
//!   ownership helpers: `ExtensionTerminal`, `ExtensionTerminals`,
//!   `ExtensionTerminalMap`, `IsExtensionTerminal`, `ForgetExtHostTerminal` and
//!   `RemoveExtensionTerminal`.
//! - `Owners` groups the ext-host terminal owner map and its helpers:
//!   `ExtHostTerminalOwnerMap`, `ExtHostTerminalOwners`,
//!   `HostIdForExtHostTerminal` and `RememberExtHostTerminal`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`Extensions::<Child>`) remains valid.
//!
//! Schema index: this file declares its categories and holds no definition of
//! its own.

pub mod Terminals;

pub mod Owners;

pub use Terminals::*;

pub use Owners::*;
