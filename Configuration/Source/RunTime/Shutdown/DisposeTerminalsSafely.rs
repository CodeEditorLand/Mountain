//! # Mountain::RunTime::Shutdown::DisposeTerminalsSafely
//!
//! ## What this is
//!
//! Disposes every active PTY through
//! `Terminal::Provider::Trait::DisposeTerminal`, collecting per-terminal errors
//! so the loop never aborts early.
//!
//! ## What it refuses
//!
//! - Any disposal errors: `Common::Enum::Unknown` summarising count and list.

use std::sync::Arc;

use CommonLibrary::{
	Environment::Requires::Trait as _,
	Error::Common,
	Terminal,
	Terminal::Provider::Trait as _,
};

use crate::{RunTime::ApplicationRunTime::ApplicationRunTime, dev_log};

impl ApplicationRunTime {
	/// Disposes terminals safely.
	pub async fn DisposeTerminalsSafely(&self) -> Result<(), Common::Enum> {
		let Capability:Arc<dyn Terminal::Provider::Trait> =
			self.Environment.Require();

		let mut TerminalIdentifiers:Vec<u64> = Vec::new();

		let _ = self
			.Environment
			.ApplicationState
			.Feature
			.Terminals
			.ActiveTerminals
			.scan::<u64, ()>(.., |Identifier, _| {
				TerminalIdentifiers.push(*Identifier);

				std::ops::ControlFlow::Continue(())
			});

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
			Err(Common::Enum::Unknown {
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
