//! # LibraryMountain::Environment::Runtime::TerminalProvider::Providers::Requests::Providers: provider checks and request sender
//!
//! Router for the provider-presence checks and the shared provider request
//! sender; each child owns one operation.

#[path = "HasTerminalCompletionProvider.rs"]
pub mod HasTerminalCompletionProvider;

#[path = "HasTerminalLinkProvider.rs"]
pub mod HasTerminalLinkProvider;

#[path = "HasTerminalProfileProvider.rs"]
pub mod HasTerminalProfileProvider;

#[path = "HasTerminalQuickFixProvider.rs"]
pub mod HasTerminalQuickFixProvider;

#[path = "SendTerminalProviderRequest.rs"]
pub mod SendTerminalProviderRequest;
