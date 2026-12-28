//! # LibraryMountain::IPC::WindServiceHandlers::UserData::Update::DownloadUpdate: fetch installer
//!
//! ## Contract
//!
//! - `Fn() -> Result<Value, String>`: handles wire method
//!   `update:downloadUpdate`; reads `Latest_Release`, selects the asset for
//!   this machine with `Platform_Asset` and downloads it with `Download_Asset`
//!   into `~/.fiddee/cache/updates/`.
//! - `MUST NOT` download when the release tag does not sort `Greater` than
//!   `Current_Version`; answers `{ notAvailable: true, type: "idle",
//!   updateType: 1 }` (mechanism: `Compare_Version` + `matches!`).
//! - `MUST` verify the downloaded bytes against the release asset's declared
//!   `size` when the feed carries one (`size > 0`); a short or oversized body
//!   is removed from the cache, together with any sidecar for that asset name,
//!   and refused with an `error` payload.
//! - `MUST` also fetch the release's optional `<asset>.sha256` sidecar into the
//!   cache beside the installer, so `Verify_Installer` can check it at apply
//!   time; a failed sidecar fetch removes the installer and any sidecar and is
//!   refused. A release that declares no sidecar removes a stale
//!   `<asset>.sha256` left by an earlier download of the same asset name, so a
//!   fresh installer is never checked against an old digest.
//! - `MUST` look the declared `size` and the sidecar up by the feed's exact
//!   asset name; `Platform_Asset` keeps the original casing and skips metadata
//!   sidecars for that reason (mechanism: `Asset_Details`).
//! - On success answers `{ explicit: true, overwrite: false, type:
//!   "downloaded", update: { path, productVersion, timestamp, url, version }
//!   }`.
//! - Refuses a release with no matching asset or a failed download: `{ error:
//!   <why>, type: "idle", updateType: 1 }` (mechanism: `match` on
//!   `Option`/`Result`).
//!
//! ## Limits
//!
//! - Always returns `Ok`; feed, asset and download failures are carried in the
//!   payload's `error` field.
//! - The asset match is a case-insensitive substring test on the asset name
//!   (`Platform_Asset`), not a manifest lookup; the first match wins. Checksum
//!   and signature sidecars are skipped.
//! - Only a per-installer `<asset>.sha256` sidecar asset is fetched; a release
//!   that publishes only a combined `SHA256SUMS` manifest leaves the installer
//!   size-checked but without a digest sidecar.

/// Returns the `downloaded` state with the cached installer path, or an
/// `idle` state carrying the error, emitting one `update:download` OTel span.
///
/// Never returns `Err`; failures are reported in the `error` field.
pub async fn Fn() -> Result<Value, String> {

	#[cfg(feature = "Telemetry")]
	let Started = crate::Diagnostics::NowNano::Fn();

	let Result = Run().await;

	crate::otel_span!(
		Common::Generated::TelemetrySchema::Event::UpdateDownload.Id(),

		Started,

		&[(
			Common::Generated::TelemetrySchema::OTelAttributes::UpdateStage,

			"download"
		)]
	);

	Result
}

async fn Run() -> Result<Value, String> {

	let Current = Current_Version();

	match Latest_Release().await {
		Ok(Release) => {
			let Tag = Release
				.get("tag")
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string();

			if !matches!(Compare_Version(&Tag, &Current), Ordering::Greater) {
				return Ok(json!({
					"notAvailable": true,
					"type": "idle",
					"updateType": 1,
				}));
			}

			let Assets = Release
				.get("assets")
				.and_then(Value::as_array)
				.cloned()
				.unwrap_or_default();

			let (Name, URL) = match Platform_Asset(&Assets) {
				Some(Found) => Found,

				None => {
					return Ok(json!({
						"error": format!(
							"release {Tag} has no asset for {} {}",

							std::env::consts::OS,

							std::env::consts::ARCH
						),
						"type": "idle",
						"updateType": 1,
					}));
				},
			};

			let SidecarName = format!("{Name}.sha256");

			let (DeclaredSize, SidecarURL) =
				Asset_Details(&Assets, &Name, &SidecarName);

			// `Download_Asset` stores the last `/` segment with spaces replaced
			// by `-`; the cache-side sidecar path mirrors that placement.
			let SidecarPath = Cache_Directory().join(format!(
				"{}.sha256",

				Name.rsplit('/').next().unwrap_or(&Name).replace(' ', "-")
			));

			match Download_Asset(&Name, &URL).await {
				Ok(Path) => {
					if DeclaredSize > 0 {
						match std::fs::metadata(&Path) {
							Ok(Metadata)

								if Verify_Size(
									Metadata.len(),

									DeclaredSize,
								) => {},

							Ok(Metadata) => {
								let _ = std::fs::remove_file(&Path);

								let _ = std::fs::remove_file(&SidecarPath);

								return Ok(json!({
									"error": format!(
										"update: downloaded {} has {} byte(s), release declares {}",

										Name,

										Metadata.len(),

										DeclaredSize
									),
									"type": "idle",
									"updateType": 1,
								}));
							},

							Err(Error) => {
								let _ = std::fs::remove_file(&Path);

								let _ = std::fs::remove_file(&SidecarPath);

								return Ok(json!({
									"error": format!(
										"update: downloaded {} is unreadable: {Error}",

										Path.display()
									),
									"type": "idle",
									"updateType": 1,
								}));
							},
						}
					}

					if let Some(SidecarURL) = SidecarURL {
						if let Err(Why) =
							Download_Asset(&SidecarName, &SidecarURL).await
						{
							let _ = std::fs::remove_file(&Path);

							let _ = std::fs::remove_file(&SidecarPath);

							return Ok(json!({
								"error": format!(
									"update: checksum sidecar for {Name} failed: {Why}"
								),
								"type": "idle",
								"updateType": 1,
							}));
						}
					} else {
						// No sidecar is published for this release: a digest
						// beside a same-named installer from an earlier
						// download must not be applied to the new bytes.
						let _ = std::fs::remove_file(&SidecarPath);
					}

					Ok(json!({
						"explicit": true,
						"overwrite": false,
						"type": "downloaded",
						"update": {
							"path": Path.to_string_lossy(),
							"productVersion": Tag.trim_start_matches('v'),
							"timestamp": Release.get("publishedAt").cloned().unwrap_or(Value::Null),
							"url": Release.get("url").cloned().unwrap_or(Value::Null),
							"version": Tag,
						},
					}))
				},

				Err(Why) => {
					Ok(json!({
						"error": Why,
						"type": "idle",
						"updateType": 1,
					}))
				},
			}
		},

		Err(Why) => {
			Ok(json!({
				"error": Why,
				"type": "idle",
				"updateType": 1,
			}))
		},
	}
}

/// The declared byte size and the optional sidecar URL of the selected asset.
///
/// Both lookups compare the feed's original asset name exactly: `Name` is the
/// original-cased name returned by `Platform_Asset`, and `SidecarName` is that
/// name with `.sha256` appended. A missing or differently-cased entry yields a
/// declared size of `0` (not declared) and no sidecar.
fn Asset_Details(
	Assets:&[Value],

	Name:&str,

	SidecarName:&str,
) -> (u64, Option<String>) {

	let DeclaredSize = Assets
		.iter()
		.find(|Each| Each.get("name").and_then(Value::as_str) == Some(Name))
		.and_then(|Each| Each.get("size").and_then(Value::as_u64))
		.unwrap_or(0);

	let SidecarURL = Assets
		.iter()
		.find(|Each| {
			Each.get("name").and_then(Value::as_str) == Some(SidecarName)
		})
		.and_then(|Each| Each.get("url").and_then(Value::as_str))
		.map(str::to_string);

	(DeclaredSize, SidecarURL)
}

#[cfg(test)]
mod Test {
	use serde_json::json;

	#[test]
	fn original_case_name_finds_declared_size_and_sidecar() {
		let Assets = vec![
			json!({
				"name": "Land_1.2.3_x64-setup.exe",
				"size": 4096,
				"url": "https://example.invalid/installer",
			}),

			json!({
				"name": "Land_1.2.3_x64-setup.exe.sha256",
				"size": 64,
				"url": "https://example.invalid/sidecar",
			}),
		];

		let (Size, Sidecar) = super::Asset_Details(
			&Assets,

			"Land_1.2.3_x64-setup.exe",

			"Land_1.2.3_x64-setup.exe.sha256",
		);

		assert_eq!(Size, 4096);

		assert_eq!(Sidecar.as_deref(), Some("https://example.invalid/sidecar"));
	}

	/// A lowercased asset name must never be used for the exact-name lookups:
	/// it would silently drop both the size check and the sidecar.
	#[test]
	fn lowercased_name_misses_both_lookups() {
		let Assets = vec![
			json!({
				"name": "Land_1.2.3_x64-setup.exe",
				"size": 4096,
				"url": "https://example.invalid/installer",
			}),

			json!({
				"name": "Land_1.2.3_x64-setup.exe.sha256",
				"url": "https://example.invalid/sidecar",
			}),
		];

		let (Size, Sidecar) = super::Asset_Details(
			&Assets,

			"land_1.2.3_x64-setup.exe",

			"land_1.2.3_x64-setup.exe.sha256",
		);

		assert_eq!(Size, 0);

		assert!(Sidecar.is_none());
	}

	#[test]
	fn missing_sidecar_is_none() {
		let Assets = vec![json!({
			"name": "Land_1.2.3_x64-setup.exe",
			"size": 4096,
			"url": "https://example.invalid/installer",
		})];

		let (Size, Sidecar) = super::Asset_Details(
			&Assets,

			"Land_1.2.3_x64-setup.exe",

			"Land_1.2.3_x64-setup.exe.sha256",
		);

		assert_eq!(Size, 4096);

		assert!(Sidecar.is_none());
	}
}

use std::cmp::Ordering;

use serde_json::{Value, json};

use super::Shared::{
	Cache::{
		Cache_Directory::Fn as Cache_Directory,
		Download_Asset::Fn as Download_Asset,
	},
	Contract::Current_Version::Fn as Current_Version,
	Installer::Verify_Size::Fn as Verify_Size,
	Version::{
		Compare_Version::Fn as Compare_Version,
		Latest_Release::Fn as Latest_Release,
		Platform_Asset::Fn as Platform_Asset,
	},
};
