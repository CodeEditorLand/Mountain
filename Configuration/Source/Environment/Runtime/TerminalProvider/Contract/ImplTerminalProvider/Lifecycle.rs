//! # LibraryMountain::Environment::Runtime::TerminalProvider::Contract::ImplTerminalProvider::Lifecycle: terminal session lifecycle methods
//!
//! Router for the terminal session lifecycle trait methods: create, send text,
//! dispose, show, hide, process id and resize; each child owns one trait
//! method implementation.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod CreateTerminal;

pub mod SendTextToTerminal;

pub mod DisposeTerminal;

pub mod ShowTerminal;

pub mod HideTerminal;

pub mod GetTerminalProcessID;

pub mod ResizeTerminal;
