//! # LibraryMountain::Environment::Runtime::TerminalProvider::Contract::ImplTerminalProvider::Registration: terminal provider registration methods
//!
//! Router for the terminal profile, link, quick-fix and completion provider
//! registration trait methods; each child owns one trait method
//! implementation.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod RegisterTerminalProfileProvider;

pub mod RegisterTerminalLinkProvider;

pub mod RegisterTerminalQuickFixProvider;

pub mod RegisterTerminalCompletionProvider;
