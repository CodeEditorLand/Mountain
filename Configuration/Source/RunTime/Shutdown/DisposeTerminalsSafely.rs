//! # LibraryMountain::RunTime::Shutdown::DisposeTerminalsSafely: terminal disposal
//!
//! ## Contract
//!
//! - `DisposeTerminalsSafely() -> Result<(), Error_Common::Enum>`: scans
//!   `ActiveTerminals` and disposes every active terminal through
//!   `Common::Services::Surface::Terminal::Provider::Trait::DisposeTerminal`,
//!   collecting per-terminal errors so the loop never aborts early.
//! - Refuses any disposal error with `Error_Common::Enum::Unknown` naming the
//!   error count and the per-terminal error list (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not surface a failed `ActiveTerminals` scan: the scan result is
//!   discarded (`let _`), so a failed scan looks like zero terminals.
//! - Does not retry a failed disposal.

impl ApplicationRunTime {
	/// Disposes every active terminal, collecting per-terminal errors.
	///
	/// # Errors
	///
	/// Returns `Error_Common::Enum::Unknown` naming the count and list of
	/// terminals whose disposal failed.
	pub async fn DisposeTerminalsSafely(
		&self,
	) -> Result<(), Error_Common::ErrorCommon> {
		let Capability: Arc<dyn Terminal::Provider::TerminalProviderTrait> =
			self.Environment.Require();

		let TerminalIdentifiers: Vec<u64> =
			self.Environment.ApplicationState.Feature.Terminals.Identifiers();

		let mut DisposalErrors: Vec<String> = Vec::new();

		for Identifier in TerminalIdentifiers {
			match Capability.DisposeTerminal(Identifier).await {
				Ok(()) => {
					dev_log!(
						"lifecycle",
						"[ApplicationRunTime] Terminal {} disposed \
						 successfully",
						Identifier
					)
				},

				Err(Error) => {
					DisposalErrors
						.push(format!("Terminal {}: {}", Identifier, Error));

					dev_log!(
						"lifecycle",
						"warn: [ApplicationRunTime] Failed to dispose \
						 terminal {}: {}",
						Identifier,
						Error
					);
				},
			}
		}

		if !DisposalErrors.is_empty() {
			Err(Error_Common::ErrorCommon::Unknown {
				Description: format!(
					"Terminal disposal completed with {} errors: {:?}",
					DisposalErrors.len(),
					DisposalErrors
				),
			})
		} else {
			Ok(())
		}
	}
}

use std::sync::Arc;

use Common::{
	Environment::Requires::EnvironmentRequires as _,
	Error::Common as Error_Common,
	Services::Surface::{
		Terminal,
		Terminal::Provider::TerminalProviderTrait as _,
	},
};

use crate::{
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
