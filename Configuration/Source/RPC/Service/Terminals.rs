//! # LibraryMountain::RPC::Service::Terminals: terminal-emulation service
//!
//! ## Contract
//!
//! - `New::Fn() -> Self` (`new`): constructs the terminal service handle with
//!   no provider attached; `ImplDefault` delegates to `Struct::new`.
//! - `Attach::Fn(Arc<dyn
//!   Common::Services::Surface::Terminal::Provider::Trait>)`: binds the real
//!   PTY provider; `IsAttached::Fn() -> bool` reports whether one is bound.
//! - `CreateTerminal`, `SendTextToTerminal`, `DisposeTerminal`, `ShowTerminal`,
//!   `HideTerminal`, `GetTerminalProcessID` and `ResizeTerminal` (one module
//!   each): delegate verbatim to the attached
//!   `Common::Services::Surface::Terminal::Provider::Trait`.
//! - `MUST` be absent unless the `terminals` feature is enabled (mechanism:
//!   `#[cfg(feature = "terminals")]` on the type and its impls).
//! - Refuses every operation while no provider is attached with
//!   `Error_Common::Enum::Unknown` naming the missing attachment (mechanism:
//!   `match` on the `Option`).
//!
//! ## Limits
//!
//! - Holds no PTY or shell state itself: all emulation lives in the attached
//!   provider (`MountainEnvironment`'s `TerminalProvider`).
//! - `Attach` is not synchronized: callers attach during composition, before
//!   the handle is shared across threads.
//! - Nothing at this level when `terminals` is disabled: the type does not
//!   exist.

/// Terminal-emulation service handle.
#[cfg(feature = "terminals")]
#[derive(Clone)]
pub struct ServiceTerminalsRow {

	/// Attached PTY provider, if any.
	Provider:
		Option<Arc<dyn Common::Services::Surface::Terminal::Provider::TerminalProviderTrait>>,
}

#[cfg(feature = "terminals")]
pub mod Control;

#[cfg(feature = "terminals")]
pub mod Operation;

#[cfg(feature = "terminals")]
use std::sync::Arc;
