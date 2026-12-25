//! # LibraryMountain::RunTime::Shutdown::DisposeTerminalsSafely: terminal disposal
//!
//! ## Contract
//!
//! - `DisposeTerminalsSafely() -> Result<(), Error_Common::Enum>`: scans
//!   `ActiveTerminals` and disposes every active terminal through
//!   `Terminal::Provider::Trait::DisposeTerminal`, collecting per-terminal
//!   errors so the loop never aborts early.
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
	) -> Result<(), Error_Common::Enum> {
		let Capability:Arc<dyn Terminal::Provider::Trait> =
			self.Environment.Require();

		let mut TerminalIdentifiers:Vec<u64> = Vec::new();

		let _ =
			self.Environment.ApplicationState.Feature.Terminals.with_active(
				|Map| {
					Map.scan::<u64, ()>(.., |Identifier, _| {
						TerminalIdentifiers.push(*Identifier);

						std::ops::ControlFlow::Continue(())
					})
				},
			);

		let mut DisposalErrors:Vec<String> = Vec::new();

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
			Err(Error_Common::Enum::Unknown {
				Description:format!(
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
	Environment::Requires::Trait as _,
	Error::Common as Error_Common,
	Terminal,
	Terminal::Provider::Trait as _,
};

use crate::{
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};
