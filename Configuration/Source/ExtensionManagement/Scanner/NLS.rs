//! # LibraryMountain::ExtensionManagement::Scanner::NLS: runtime NLS resolution over generated bundles
//!
//! ## Contract
//!
//! - `Resolve_Manifest(<RunTime>, <ExtensionPath>, <Directory>, <Builtin>,
//!   <Manifest>)`: resolves `%placeholder%` strings in one extension manifest
//!   through `Common::Localization::Resolver`: generated default rows for
//!   built-in directories they cover, installed `package.nls.json` for every
//!   other directory, and localized `package.nls.<locale>.json` overlays least
//!   specific first. Logs the loaded-key count and the replaced / unresolved
//!   counts.
//!
//! ## Limits
//!
//! - Installed reads are best-effort: an unreadable bundle is skipped silently,
//!   a malformed one logs a warning and is skipped, and unresolved placeholders
//!   stay literal.
//! - The host environment (`--locale`, `VSCODE_NLS_CONFIG`, `VSLANG`, `LC_ALL`,
//!   `LC_MESSAGES`, `LANG`) supplies the preferred display locales; the
//!   normalization itself is
//!   `Common::Localization::Resolver::Preferred_Locales`.

/// Resolve one extension manifest's NLS placeholders through the shared
/// resolver and log the per-extension summary.
pub(in crate::ExtensionManagement::Scanner) async fn Resolve_Manifest(
	RunTime: &Arc<ApplicationRunTime>,

	ExtensionPath: &PathBuf,

	Directory: &str,

	Builtin: bool,

	Manifest: &mut Value,
) {
	let Placeholders_Needed =
		Hosted::ExtensionManifest::Localization::ContainsPlaceholders::Fn(
			Manifest,
		);

	let Locales = Preferred_Locales();

	let Plan = Common::Localization::Resolver::Plan_Extension_Bundles(
		Directory,
		ExtensionPath,
		Builtin,
		&Locales,
	);

	let Default = match &Plan.Default_Path {
		Some(Path) => Read_Bundle(RunTime, Path).await,

		None => None,
	};

	let mut Overlays = Vec::new();

	// Only pay for locale-bundle probes when the manifest actually needs NLS,
	// a generated/default bundle exists, or a default bundle loaded; an
	// English-only manifest with no placeholders cannot be localized.
	if Plan.Use_Generated || Placeholders_Needed || Default.is_some() {
		for Path in &Plan.Overlay_Paths {
			if let Some(Localized) = Read_Bundle(RunTime, Path).await {
				Overlays.push(Localized);
			}
		}
	}

	match Common::Localization::Resolver::Assemble_Extension_Messages(
		Directory, Builtin, Default, &Overlays,
	) {
		Some(NLS) => {
			dev_log!(
				"nls",
				"[LandFix:NLS] loaded {} keys for {}",
				NLS.len(),
				ExtensionPath.display()
			);

			let (Replaced, Unresolved) =
				Common::Localization::Resolver::Resolve_Manifest(
					Manifest, &NLS,
				);

			dev_log!(
				"nls",
				"[LandFix:NLS] {} → {} replaced, {} unresolved placeholders",
				ExtensionPath.display(),
				Replaced,
				Unresolved
			);
		},

		None => {
			if Placeholders_Needed {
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
		},
	}
}

/// Collect the raw host locale candidates in precedence order.
fn Preferred_Locales() -> Vec<String> {
	let mut Candidates: Vec<String> = Vec::new();

	if let Some(Locale) = crate::CLI::LaunchOverrides::Get().Locale.as_deref() {
		Candidates.push(Locale.to_string());
	}

	if let Some(Config) = Hosted::Environment::Read::String("VSCODE_NLS_CONFIG")
	{
		if let Ok(Parsed) = serde_json::from_str::<Value>(&Config) {
			if let Some(Locale) = Parsed.get("locale").and_then(Value::as_str) {
				Candidates.push(Locale.to_string());
			}
		}
	}

	for Key in ["VSLANG", "LC_ALL", "LC_MESSAGES", "LANG"] {
		if let Some(Raw) = Hosted::Environment::Read::String(Key) {
			Candidates.push(Raw);
		}
	}

	Common::Localization::Resolver::Preferred_Locales(&Candidates)
}

/// Read and flatten one installed NLS bundle through the runtime effect path.
async fn Read_Bundle(
	RunTime: &Arc<ApplicationRunTime>,

	Path: &PathBuf,
) -> Option<Map<String, Value>> {
	let Content = match RunTime.Run(ReadFile(Path.clone())).await {
		Ok(Bytes) => Bytes,

		Err(_) => {
			return None;
		},
	};

	let Parsed: Value = match serde_json::from_slice(&Content) {
		Ok(Parsed) => Parsed,

		Err(Error) => {
			dev_log!(
				"nls",
				"warn: [LandFix:NLS] failed to parse {}: {}",
				Path.display(),
				Error
			);

			return None;
		},
	};

	Common::Localization::Resolver::Flatten_Bundle(&Parsed)
}

use std::{path::PathBuf, sync::Arc};

use Common::{
	Effect::RunTime::EffectRunTime as _,
	FileSystem::ReadFile::Fn as ReadFile,
};
use serde_json::{Map, Value};

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;
