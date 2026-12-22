//! # LibraryMountain::RPC::Terminals: terminal-emulation service
//!
//! ## Contract
//!
//! - `Struct::new() -> Self`: constructs the terminal service handle with no
//!   provider attached.
//! - `Default::default() -> Self`: delegates to `Struct::new`.
//! - `Attach(Arc<dyn Common::Terminal::Provider::Trait>)`: binds the real PTY
//!   provider; `IsAttached() -> bool` reports whether one is bound.
//! - `CreateTerminal`, `SendTextToTerminal`, `DisposeTerminal`, `ShowTerminal`,
//!   `HideTerminal`, `GetTerminalProcessID` and `ResizeTerminal`: delegate
//!   verbatim to the attached `Common::Terminal::Provider::Trait`.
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
#[cfg(feature = "terminals")]
use std::sync::Arc;

#[cfg(feature = "terminals")]
use Common::{
	Error::Common as Error_Common,
	Terminal::Provider::Trait as _,
};

#[cfg(feature = "terminals")]
use serde_json::Value;

/// Terminal-emulation service handle.
#[cfg(feature = "terminals")]
#[derive(Clone)]
pub struct Struct {

	/// Attached PTY provider, if any.
	Provider:Option<Arc<dyn Common::Terminal::Provider::Trait>>,
}

#[cfg(feature = "terminals")]
impl Struct {

	/// Creates a new terminal service handle.
	pub fn new() -> Self { Self { Provider:None } }

	/// Binds the real terminal provider.
	pub fn Attach(
		&mut self,

		Provider:Arc<dyn Common::Terminal::Provider::Trait>,
	) {
		self.Provider = Some(Provider);
	}

	/// Returns whether a provider is attached.
	pub fn IsAttached(&self) -> bool { self.Provider.is_some() }

	/// Error returned when an operation runs without a provider.
	fn Missing() -> Error_Common::Enum {
		Error_Common::Enum::Unknown {
			Description:"RPC::Terminals: no terminal provider attached"
				.to_string(),
		}
	}

	/// Creates a terminal through the attached provider.
	///
	/// # Errors
	///
	/// Returns `Unknown` when no provider is attached, or the provider's error.
	pub async fn CreateTerminal(
		&self,

		OptionsValue:Value,
	) -> Result<Value, Error_Common::Enum> {
		match &self.Provider {
			Some(Provider) => Provider.CreateTerminal(OptionsValue).await,

			None => Err(Self::Missing()),
		}
	}

	/// Sends text to a terminal through the attached provider.
	///
	/// # Errors
	///
	/// Returns `Unknown` when no provider is attached, or the provider's error.
	pub async fn SendTextToTerminal(
		&self,

		TerminalID:u64,

		Text:String,
	) -> Result<(), Error_Common::Enum> {
		match &self.Provider {
			Some(Provider) => {
				Provider.SendTextToTerminal(TerminalID, Text).await
			},

			None => Err(Self::Missing()),
		}
	}

	/// Disposes a terminal through the attached provider.
	///
	/// # Errors
	///
	/// Returns `Unknown` when no provider is attached, or the provider's error.
	pub async fn DisposeTerminal(
		&self,

		TerminalID:u64,
	) -> Result<(), Error_Common::Enum> {
		match &self.Provider {
			Some(Provider) => Provider.DisposeTerminal(TerminalID).await,

			None => Err(Self::Missing()),
		}
	}

	/// Shows a terminal through the attached provider.
	///
	/// # Errors
	///
	/// Returns `Unknown` when no provider is attached, or the provider's error.
	pub async fn ShowTerminal(
		&self,

		TerminalID:u64,

		PreserveFocus:bool,
	) -> Result<(), Error_Common::Enum> {
		match &self.Provider {
			Some(Provider) => {
				Provider.ShowTerminal(TerminalID, PreserveFocus).await
			},

			None => Err(Self::Missing()),
		}
	}

	/// Hides a terminal through the attached provider.
	///
	/// # Errors
	///
	/// Returns `Unknown` when no provider is attached, or the provider's error.
	pub async fn HideTerminal(
		&self,

		TerminalID:u64,
	) -> Result<(), Error_Common::Enum> {
		match &self.Provider {
			Some(Provider) => Provider.HideTerminal(TerminalID).await,

			None => Err(Self::Missing()),
		}
	}

	/// Reads a terminal's process id through the attached provider.
	///
	/// # Errors
	///
	/// Returns `Unknown` when no provider is attached, or the provider's error.
	pub async fn GetTerminalProcessID(
		&self,

		TerminalID:u64,
	) -> Result<Option<u32>, Error_Common::Enum> {
		match &self.Provider {
			Some(Provider) => Provider.GetTerminalProcessID(TerminalID).await,

			None => Err(Self::Missing()),
		}
	}

	/// Resizes a terminal through the attached provider.
	///
	/// # Errors
	///
	/// Returns `Unknown` when no provider is attached, or the provider's error.
	pub async fn ResizeTerminal(
		&self,

		TerminalID:u64,

		Columns:u16,

		Rows:u16,
	) -> Result<(), Error_Common::Enum> {
		match &self.Provider {
			Some(Provider) => {
				Provider.ResizeTerminal(TerminalID, Columns, Rows).await
			},

			None => Err(Self::Missing()),
		}
	}
}

#[cfg(feature = "terminals")]
impl Default for Struct {

	/// Creates a new terminal service handle through `Struct::new`.
	fn default() -> Self { Self::new() }
}
