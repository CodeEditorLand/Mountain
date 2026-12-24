//! # LibraryMountain::Environment: provider container
//!
//! ## Contract
//!
//! - `MountainEnvironment` implements every provider trait (authentication,
//!   chat, command, comments, configuration, document, file system, watcher,
//!   IPC, keybinding, language features, language model, localization, output,
//!   search, secret, SCM, status bar, storage, synchronization, tasks,
//!   terminal, testing, tree view, UI, webview, window, workspace and extension
//!   management) with `ProviderTraitImplMacro` generating the `Requires<dyn T>`
//!   boilerplate.
//! - `MUST` expose each provider module through its declared path; the module
//!   tree is the provider registry.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its provider.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Core provider modules.
pub mod Core;

/// Workspace provider modules.
pub mod Workspace;

/// Language provider modules.
pub mod Language;

/// Runtime provider modules.
pub mod Runtime;

/// Interface provider modules.
pub mod Interface;

/// Transport provider modules.
pub mod Transport;

pub use Core::*;

pub use Workspace::*;

pub use Language::*;

pub use Runtime::*;

pub use Interface::*;

pub use Transport::*;
