//! # LibraryMountain::ExtensionManagement::Gallery::Version::Row::Version_Row: Version_Row

/// One row of the gallery `versions` array.
pub(in crate::ExtensionManagement::Gallery) fn Fn(
	Version: &str,

	TargetPlatform: &str,

	PreRelease: bool,

	Download: &str,

	Engine: &str,

	Signature: &str,

	Translations: &[(String, String)],
) -> Value {
	let mut Files: Vec<Value> = Vec::new();

	if !Download.is_empty() {
		Files.push(json!({
			"assetType": "Microsoft.VisualStudio.Services.VSIXPackage",
			"source": Download,
		}));
	}

	if !Signature.is_empty() {
		Files.push(json!({
			"assetType": "Microsoft.VisualStudio.Services.VsixSignature",
			"source": Signature,
		}));
	}

	for (Locale, URL) in Translations {
		Files.push(json!({
			"assetType": format!("Microsoft.VisualStudio.Code.Translation.{Locale}"),
			"source": URL,
		}));
	}

	json!({
		"assetUri": Download,
		"engine": Engine,
		"fallbackAssetUri": Download,
		"files": Files,
		"isPreReleaseVersion": PreRelease,
		"properties": [],
		"targetPlatform": TargetPlatform,
		"version": Version,
	})
}

use std::{
	cmp::Ordering,
	path::PathBuf,
	sync::{
		OnceLock,
		atomic::{AtomicU64, Ordering as AtomicOrdering},
	},
	time::{SystemTime, UNIX_EPOCH},
};

use serde_json::{Map, Value, json};
