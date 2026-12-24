//! # LibraryMountain::RPC::Cocoon::CocoonService::Terminal: terminal handlers
//!
//! ## Contract
//!
//! - Declares the five terminal-domain handler modules: `AcceptTerminalClosed`,
//!   `AcceptTerminalOpened`, `AcceptTerminalProcessData`,
//!   `AcceptTerminalProcessID` and `ResizeTerminal`.
//! - Only `ResizeTerminal` has a live caller: the `terminal.resize`
//!   notification reaches it through `GenericNotification::TerminalResize`. The
//!   four `AcceptTerminal*` modules are legacy typed handlers with no RPC in
//!   `Vine.proto` and no live caller; they are retained as legacy reference
//!   only and their `//! ## Legacy` header keeps them out of `SkyChannels.ts`
//!   `EmittedFrom`.
//! - `MUST` expose each handler only through its child module (mechanism: `pub
//!   mod` declarations).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `ResizeTerminal` owns the live
//!   resize handler, and the four `AcceptTerminal*` children are retained
//!   legacy reference only.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.
/// Legacy (unreachable) AcceptTerminalClosed handler: forwards a
/// terminal-closed notification to Sky.
pub mod AcceptTerminalClosed;

/// Legacy (unreachable) AcceptTerminalOpened handler: forwards a
/// terminal-opened notification to Sky.
pub mod AcceptTerminalOpened;

/// Legacy (unreachable) AcceptTerminalProcessData handler: forwards process
/// output from a terminal.
pub mod AcceptTerminalProcessData;

/// Legacy (unreachable) AcceptTerminalProcessID handler: forwards the
/// terminal's resolved PID to Sky.
pub mod AcceptTerminalProcessID;

/// ResizeTerminal handler: resizes an open terminal.
pub mod ResizeTerminal;
