//! # LibraryMountain::Environment::Runtime::TerminalProvider::Providers::Requests::Operations: terminal provider operations
//!
//! Router for the terminal link, profile and provider operations; each child
//! owns one operation.

#[path = "ActivateTerminalLink.rs"]
pub mod ActivateTerminalLink;

#[path = "CreateContributedProfileTerminal.rs"]
pub mod CreateContributedProfileTerminal;

#[path = "ProvideTerminalCompletions.rs"]
pub mod ProvideTerminalCompletions;

#[path = "ProvideTerminalLinks.rs"]
pub mod ProvideTerminalLinks;

#[path = "ProvideTerminalQuickFixes.rs"]
pub mod ProvideTerminalQuickFixes;
