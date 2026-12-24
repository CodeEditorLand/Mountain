//! # LibraryMountain::ExtensionManagement::Scanner::Nls::LoadNLSBundle: LoadNLSBundle

use std::{cmp::Ordering, path::PathBuf, sync::Arc};

use Common::{
	Effect::RunTime::Trait as _,
	Error::Common as Error_Common,
	FileSystem::{
		DTO::Type,
		ReadDirectory::Fn as ReadDirectory,
		ReadFile::Fn as ReadFile,
	},
	Probe::ExtensionScan,
};
use futures::future::join_all;
use serde_json::{Map, Value};
use tauri::Manager;

use crate::{
	ApplicationState::{
		DTO::Extension::ExtensionDescriptionStateDTO::Struct as ExtensionDescriptionStateDTO,
		State::ApplicationState::Struct as ApplicationState,
	},
	Environment::Utility,
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};

use crate::ExtensionManagement::Scanner::Nls::Preferred_Locales;
use crate::ExtensionManagement::Scanner::Nls::Read_NLS_File;

/// Load an extension's NLS bundles into a `{key → string}` map: the English
/// default `package.nls.json` overlaid with any `package.nls.<locale>.json` for
/// the current display locale(s). Returns `None` when no bundle is readable;
/// placeholders stay as-is in that case.
/// The `PlaceholdersNeeded` flag downgrades the "no bundle" warning when the
/// caller already proved the manifest has no `%placeholder%` entries to
/// resolve - in that case the bundle is optional and its absence is benign.
pub(in crate::ExtensionManagement::Scanner) async fn Fn(
	RunTime:&Arc<ApplicationRunTime>,

	ExtensionPath:&PathBuf,

	PlaceholdersNeeded:bool,
) -> Option<Map<String, Value>> {
	let mut Resolved = Map::new();

	let mut Loaded_Any = false;

	let Base_Path = ExtensionPath.join("package.nls.json");

	if let Some(Base) = Read_NLS_File::Fn(RunTime, &Base_Path).await {
		Loaded_Any = true;

		for (Key, Value) in Base {
			Resolved.insert(Key, Value);
		}
	}

	// Only pay for locale-bundle probes when the manifest actually needs NLS
	// or a default bundle exists; an English-only manifest with no
	// placeholders cannot be localized.
	if Loaded_Any || PlaceholdersNeeded {
		// Least specific first so a `zh-cn` bundle overrides a generic `zh`.
		for Locale in Preferred_Locales::Fn().into_iter().rev() {
			let Localized_Path =
				ExtensionPath.join(format!("package.nls.{Locale}.json"));

			if let Some(Localized) =
				Read_NLS_File::Fn(RunTime, &Localized_Path).await
			{
				Loaded_Any = true;

				for (Key, Value) in Localized {
					Resolved.insert(Key, Value);
				}
			}
		}
	}

	if !Loaded_Any {
		if PlaceholdersNeeded {
			dev_log!(
				"nls",
				"[LandFix:NLS] no bundle for {}",
				ExtensionPath.display()
			);
		} else {
			dev_log!(
				"nls",
				"[LandFix:NLS] {} has no placeholders, no bundle needed",
				ExtensionPath.display()
			);
		}

		return None;
	}

	dev_log!(
		"nls",
		"[LandFix:NLS] loaded {} keys for {}",
		Resolved.len(),
		ExtensionPath.display()
	);

	Some(Resolved)
}
