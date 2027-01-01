//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericRequest: request atoms
//!
//! ## Contract
//!
//! - Declares `Commands`, `Dispatcher`, `FileSystem`, `Languages`,
//!   `FindTextInFiles`, `Parameters`, `Passthrough`, `Providers` and
//!   `WindowDialogs`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Commands`, `Dispatcher`,
//!   `FileSystem`, `FindTextInFiles`, `Languages`, `Parameters`, `Passthrough`,
//!   `Providers` and `WindowDialogs` own request handling. Secret storage is
//!   owned by the one
//!   `secrets:workbench` channel (`WindServiceHandlers/Editor/Secrets`), not
//!   by a GenericRequest route.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.
pub mod Commands;

pub mod Dispatcher;

pub mod FileSystem;

/// Workspace text-search handler for the Relay `findTextInFiles` wire.
pub mod FindTextInFiles;

/// MainThread language tokenization handlers forwarded to Sky.
pub mod Languages;

/// Shape adapters for object and positional-array request parameters.
pub mod Parameters;

/// Track effect-router fallback for methods outside the explicit route table.
pub mod Passthrough;

/// Provider-boundary and external-URI handlers.
pub mod Providers;

pub mod WindowDialogs;
