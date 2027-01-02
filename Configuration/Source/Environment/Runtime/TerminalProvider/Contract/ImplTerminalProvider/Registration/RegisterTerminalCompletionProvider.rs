//! # LibraryMountain::Environment::Runtime::TerminalProvider::Contract::ImplTerminalProvider::Registration::RegisterTerminalCompletionProvider: registers a terminal completion provider in the service registry

/// Registers a terminal completion provider in the service registry.
pub(crate) async fn Fn(
	Environment: &MountainEnvironment,

	ProviderHandle: u32,

	SideCarIdentifier: String,
) -> Result<(), Error_Common::ErrorCommon> {
	RequireProviderHandle(ProviderHandle)?;
	crate::MainThreadWrite!(
		Environment.ApplicationState
			.Feature
			.MainThread
			.Services
			.TerminalCompletionProviders,
		Insert(
			ProviderHandle.to_string(),
			json!({
				"handle": ProviderHandle,
				"sidecar": SideCarIdentifier,
			}),
		)
	);

	Ok(())
}

use Common::Error::Common as Error_Common;
use serde_json::json;

use crate::Environment::MountainEnvironment::MountainEnvironment;
use crate::Environment::Runtime::TerminalProvider::Profiles::Launch::RequireProviderHandle::Fn as RequireProviderHandle;
