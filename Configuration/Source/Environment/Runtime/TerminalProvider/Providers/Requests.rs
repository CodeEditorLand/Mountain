//! # LibraryMountain::Environment::Runtime::TerminalProvider::Providers::Requests: terminal provider requests
//!
//! ## Categories
//!
//! - `Providers` groups the provider-presence checks and the shared provider
//!   request sender: `HasTerminalCompletionProvider`,
//!   `HasTerminalLinkProvider`, `HasTerminalProfileProvider`,
//!   `HasTerminalQuickFixProvider` and `SendTerminalProviderRequest`.
//! - `Operations` groups the terminal link, profile and provider operations:
//!   `ActivateTerminalLink`, `CreateContributedProfileTerminal`,
//!   `ProvideTerminalCompletions`, `ProvideTerminalLinks` and
//!   `ProvideTerminalQuickFixes`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`Requests::<Child>`) remains valid.
//!
//! Schema index: this file declares its categories and holds no definition of
//! its own.

pub mod Providers;

pub mod Operations;

pub use Providers::*;

pub use Operations::*;
