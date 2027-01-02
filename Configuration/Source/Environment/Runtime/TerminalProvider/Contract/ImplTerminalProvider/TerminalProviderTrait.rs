//! # LibraryMountain::Environment::Runtime::TerminalProvider::Contract::ImplTerminalProvider::TerminalProviderTrait: creates a new terminal instance, spawns a PTY, and manages its I/O

#[async_trait]
impl Terminal::Provider::TerminalProviderTrait for MountainEnvironment {
	/// Creates a new terminal instance, spawns a PTY, and manages its I/O.
	async fn CreateTerminal(
		&self,

		OptionsValue: Value,
	) -> Result<Value, Error_Common::ErrorCommon> {
		super::Lifecycle::CreateTerminal::Fn(self, OptionsValue).await
	}

	/// Sends `Text` to the terminal's input channel.
	///
	/// # Errors
	///
	/// Returns `IPCError` when the terminal is unknown or has no input channel,
	/// or when the channel send fails.
	async fn SendTextToTerminal(
		&self,

		TerminalID: u64,

		Text: String,
	) -> Result<(), Error_Common::ErrorCommon> {
		super::Lifecycle::SendTextToTerminal::Fn(self, TerminalID, Text).await
	}

	/// Removes the terminal from state and drops its PTY handle.
	///
	/// Unknown ids return `Ok(())`.
	async fn DisposeTerminal(
		&self,

		TerminalID: u64,
	) -> Result<(), Error_Common::ErrorCommon> {
		super::Lifecycle::DisposeTerminal::Fn(self, TerminalID).await
	}

	/// Emits `TerminalShow` for the terminal.
	///
	/// # Errors
	///
	/// Returns `UserInterfaceInteraction` when the event cannot be emitted.
	async fn ShowTerminal(
		&self,

		TerminalID: u64,

		PreserveFocus: bool,
	) -> Result<(), Error_Common::ErrorCommon> {
		super::Lifecycle::ShowTerminal::Fn(self, TerminalID, PreserveFocus).await
	}

	/// Emits `TerminalHide` for the terminal.
	///
	/// # Errors
	///
	/// Returns `UserInterfaceInteraction` when the event cannot be emitted.
	async fn HideTerminal(
		&self,

		TerminalID: u64,
	) -> Result<(), Error_Common::ErrorCommon> {
		super::Lifecycle::HideTerminal::Fn(self, TerminalID).await
	}

	/// Returns the OS process id of the terminal's shell, or `None` when the
	/// terminal is unknown or has no recorded pid.
	async fn GetTerminalProcessID(
		&self,

		TerminalID: u64,
	) -> Result<Option<u32>, Error_Common::ErrorCommon> {
		super::Lifecycle::GetTerminalProcessID::Fn(self, TerminalID).await
	}

	/// Resizes the terminal's PTY to `Columns` x `Rows`.
	///
	/// # Errors
	///
	/// Returns `InvalidArgument` when `Columns` or `Rows` is zero, and
	/// `IPCError` when the terminal or its PTY master is missing or the resize
	/// fails.
	async fn ResizeTerminal(
		&self,

		TerminalID: u64,

		Columns: u16,

		Rows: u16,
	) -> Result<(), Error_Common::ErrorCommon> {
		super::Lifecycle::ResizeTerminal::Fn(self, TerminalID, Columns, Rows).await
	}

	/// Registers a terminal profile provider under `ProviderHandle` in the
	/// shared provider registry (`ProviderType::TerminalProfile`).
	async fn RegisterTerminalProfileProvider(
		&self,

		ProviderHandle: u32,

		SideCarIdentifier: String,
	) -> Result<(), Error_Common::ErrorCommon> {
		super::Registration::RegisterTerminalProfileProvider::Fn(self, ProviderHandle, SideCarIdentifier).await
	}

	/// Registers a terminal link provider under `ProviderHandle` in the
	/// shared provider registry (`ProviderType::TerminalLink`).
	async fn RegisterTerminalLinkProvider(
		&self,

		ProviderHandle: u32,

		SideCarIdentifier: String,
	) -> Result<(), Error_Common::ErrorCommon> {
		super::Registration::RegisterTerminalLinkProvider::Fn(self, ProviderHandle, SideCarIdentifier).await
	}

	/// Registers a terminal quick-fix provider in the service registry.
	async fn RegisterTerminalQuickFixProvider(
		&self,

		ProviderHandle: u32,

		SideCarIdentifier: String,
	) -> Result<(), Error_Common::ErrorCommon> {
		super::Registration::RegisterTerminalQuickFixProvider::Fn(self, ProviderHandle, SideCarIdentifier).await
	}

	/// Registers a terminal completion provider in the service registry.
	async fn RegisterTerminalCompletionProvider(
		&self,

		ProviderHandle: u32,

		SideCarIdentifier: String,
	) -> Result<(), Error_Common::ErrorCommon> {
		super::Registration::RegisterTerminalCompletionProvider::Fn(self, ProviderHandle, SideCarIdentifier).await
	}

}

use async_trait::async_trait;
use serde_json::Value;

use Common::{
	Error::Common as Error_Common,
	Services::Surface::{Terminal, Terminal::Provider::TerminalProviderTrait as _},
};

use crate::Environment::MountainEnvironment::MountainEnvironment;
