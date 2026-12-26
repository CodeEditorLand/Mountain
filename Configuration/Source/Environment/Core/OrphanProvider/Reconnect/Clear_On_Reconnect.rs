//! # LibraryMountain::Environment::Core::OrphanProvider::Reconnect::Clear_On_Reconnect: leaf

/// Drops the orphan-contract state when a new Cocoon channel opens.
///
/// Called from `CocoonService::open_channel_from_mountain` after stale
/// outbound channels are superseded. The restarted extension host re-registers
/// its URI handlers, progress reports, shell integrations and file-decoration
/// providers; any entry still present here belongs to the dead host. The
/// legacy scheme-keyed `Feature.ExternalURIOpeners` mirror is cleared too so a
/// stale opener cannot survive a reconnect after `URIOpeners` is emptied.
pub async fn Fn(Environment:&MountainEnvironment) {
	let Services = &Environment.ApplicationState.Feature.MainThread.Services;

	crate::MainThreadWrite!(Services.URIOpeners, Clear());

	{
		let LegacyOpeners =
			&Environment.ApplicationState.Feature.ExternalURIOpeners;

		let mut LegacySchemes:Vec<String> = Vec::new();

		let _ = LegacyOpeners.scan::<String, ()>(.., |Scheme, _| {
			LegacySchemes.push(Scheme.to_string());

			std::ops::ControlFlow::Continue(())
		});

		for Scheme in LegacySchemes {
			LegacyOpeners.remove(&Scheme);
		}
	}

	crate::MainThreadWrite!(Services.ProgressReports, Clear());

	crate::MainThreadWrite!(Services.ShellIntegrations, Clear());

	// The restarted extension host re-registers its terminal providers from
	// scratch; drop the previous host's callback phases so
	// `Terminal.GetProviders`/`TerminalProviderPhasesSnapshot` cannot report
	// stale Requested/Reply/Activated rows.
	crate::Environment::TerminalProvider::Providers::Phase::ClearTerminalProviderPhases::Fn();

	let Registration =
		&Environment.ApplicationState.Extension.ProviderRegistration;

	let mut DecorationHandles:Vec<u64> = Vec::new();

	let _ = Registration.LanguageProviders.scan::<u64, ()>(
		..,
		|Handle, Provider| {
			if matches!(
				&Provider.ProviderType,
				ProviderType::Enum::FileDecoration
			) {
				DecorationHandles.push(*Handle);
			}

			std::ops::ControlFlow::Continue(())
		},
	);

	for Handle in DecorationHandles {
		#[cfg(not(feature = "ReactorExtensionState"))]
		Registration.UnregisterProvider(Handle as u32);

		#[cfg(feature = "ReactorExtensionState")]
		Registration.UnregisterProvider(Handle as u32).await;
	}
}

use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::Emitter;
use url::Url;
use Common::{
	Decoration,
	Error::Common as Error_Common,
	LanguageFeature::DTO::ProviderType,
	Progress,
	Terminal,
	URIHandler,
};

use crate::{
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::Struct as ProviderRegistrationDTO,
	Environment::MountainEnvironment::MountainEnvironment,
};
