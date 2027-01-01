//! # LibraryMountain::IPC::WindServiceHandlers::UserData::Update::DownloadUpdate: fetch installer
//!
//! ## Contract
//!
//! - `Fn(RunTime:Arc<ApplicationRunTime>) -> Result<Value, String>`: handles
//!   wire method `update:downloadUpdate`.
//! - With `AirIntegration` compiled and a healthy Air updates daemon attached
//!   to the runtime environment, checks the daemon's configured update server,
//!   downloads the offered package through the Air `DownloadUpdate` RPC into
//!   `~/.fiddee/cache/updates/update-<version>.bin` with the manifest
//!   checksum, writes the manifest Ed25519 signature to `<path>.sig`, verifies
//!   the package with `Verify_Installer`, and answers the `downloaded`
//!   payload; an Air check RPC failure falls back to the native feed.
//! - Native path: reads `Latest_Release`, selects the asset for this machine
//!   with `Platform_Asset` and downloads it with `Download_Asset` into
//!   `~/.fiddee/cache/updates/`.
//! - `MUST NOT` download when the release tag does not sort `Greater` than
//!   `Current_Version`; answers `{ notAvailable: true, type: "idle",
//!   updateType: 1 }` (mechanism: `Compare_Version` + `matches!`).
//! - `MUST` verify the downloaded bytes against the release asset's declared
//!   `size` when the feed carries one (`size > 0`); a short or oversized body
//!   is removed from the cache, together with every sidecar for that asset
//!   name, and refused with an `error` payload.
//! - `MUST` fetch the release's optional `<asset>.sha256`, `<asset>.asc` and
//!   `<asset>.sig` sidecar assets into the cache beside the installer so
//!   `Verify_Installer` can check them; a failed sidecar fetch removes the
//!   installer and every sidecar and is refused. A release that declares no
//!   sidecar removes a stale sidecar left by an earlier download of the same
//!   asset name.
//! - `MUST` look the declared `size` and the sidecars up by the feed's exact
//!   asset name; `Platform_Asset` keeps the original casing and skips metadata
//!   sidecars for that reason (mechanism: `Asset_Details`).
//! - `MUST` verify the downloaded installer with `Verify_Installer` (cache
//!   containment, optional SHA-256 sidecar and platform code signature) before
//!   answering `downloaded`; a failed verification removes the installer and
//!   sidecars and is refused with an `error` payload.
//! - On success answers `{ explicit: true, overwrite: false, type:
//!   "downloaded", update: { path, productVersion, timestamp, url, version }
//!   }`.
//! - Refuses a release with no matching asset or a failed download: `{ error:
//!   <why>, type: "idle", updateType: 1 }` (mechanism: `match` on
//!   `Option`/`Result`).
//!
//! ## Limits
//!
//! - Always returns `Ok`; feed, asset, download and verification failures are
//!   carried in the payload's `error` field.
//! - The asset match is a case-insensitive substring test on the asset name
//!   plus the host's installer extension (`Platform_Asset`), not a manifest
//!   lookup; the first match wins.
//! - Sidecars are optional on the native feed: a release that publishes no
//!   `.sig` or `.asc` still passes on Windows and macOS when the embedded
//!   Authenticode or Gatekeeper signature verifies; on Linux `Verify_Installer`
//!   refuses a package with neither `.asc` nor `.sig`.
//! - The Air path reports `timestamp: null` because the Air check RPC carries
//!   no publication timestamp.

/// Returns the `downloaded` state with the cached installer path, or an
/// `idle` state carrying the error, emitting one `update:download` OTel span.
///
/// Never returns `Err`; failures are reported in the `error` field.
pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,
) -> Result<Value, String> {

	#[cfg(feature = "Telemetry")]
	let Started = crate::Diagnostics::NowNano::Fn();

	let Result = Run(RunTime).await;

	crate::otel_span!(
		Common::Generated::TelemetrySchema::Event::UpdateDownload.ID(),

		Started,

		&[(
			Common::Generated::TelemetrySchema::OTelAttributes::UpdateStage,

			"download"
		)]
	);

	Result
}

async fn Run(RunTime:Arc<ApplicationRunTime>) -> Result<Value, String> {

	#[cfg(feature = "AirIntegration")]
	{
		if let Some(mut Client) = Shared_Air::Client(&RunTime).await {
		if let Some(Payload) = Air_Download(&mut Client).await {
			return Ok(Payload);
		}
		}
	}

	#[cfg(not(feature = "AirIntegration"))]
	let _ = &RunTime;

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

			let Sha256Name = format!("{Name}.sha256");

			let AscName = format!("{Name}.asc");

			let SigName = format!("{Name}.sig");

			let (DeclaredSize, Sha256URL, AscURL, SigURL) = Asset_Details(
				&Assets,

				&Name,

				&Sha256Name,

				&AscName,

				&SigName,
			);

			// `Download_Asset` stores the last `/` segment with spaces replaced
			// by `-`; the cache-side sidecar paths mirror that placement.
			let CacheName = Name
				.rsplit('/')
				.next()
				.unwrap_or(&Name)
				.replace(' ', "-");

			let Sha256Path = Cache_Directory().join(format!("{CacheName}.sha256"));

			let AscPath = Cache_Directory().join(format!("{CacheName}.asc"));

			let SigPath = Cache_Directory().join(format!("{CacheName}.sig"));

			let Remove_All = |Installer:&Path| {
				let _ = std::fs::remove_file(Installer);

				let _ = std::fs::remove_file(&Sha256Path);

				let _ = std::fs::remove_file(&AscPath);

				let _ = std::fs::remove_file(&SigPath);
			};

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
								Remove_All(&Path);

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
								Remove_All(&Path);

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

					for (Suffix, URL, Sidecar) in [
						("sha256", Sha256URL, &Sha256Path),

						("asc", AscURL, &AscPath),

						("sig", SigURL, &SigPath),
					] {
						match URL {
							Some(URL) => {
								let SidecarName = format!("{Name}.{Suffix}");

								if let Err(Why) =
									Download_Asset(&SidecarName, &URL).await
								{
									Remove_All(&Path);

									return Ok(json!({
										"error": format!(
											"update: {Suffix} sidecar for {Name} failed: {Why}"
										),
										"type": "idle",
										"updateType": 1,
									}));
								}
							},

							None => {
								// No sidecar is published for this release: a sidecar
								// beside a same-named installer from an earlier download
								// must not be applied to the new bytes.
								let _ = std::fs::remove_file(Sidecar);
							},
						}
					}

					if let Err(Why) = Verify_Installer(&Path) {
						Remove_All(&Path);

						return Ok(json!({
							"error": Why,
							"type": "idle",
							"updateType": 1,
						}));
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

/// Downloads the offered package through the Air daemon, writes its `.sig`
/// sidecar and verifies it; `None` means the Air check RPC failed and the
/// caller falls back to the native GitHub feed.
#[cfg(feature = "AirIntegration")]
async fn Air_Download(
	Client:&mut AirServiceClient<tonic::transport::Channel>,
) -> Option<Value> {

	let Answer = match Shared_Air::Check(Client, &Current_Version()).await {
		Ok(Answer) => Answer,

		Err(Why) => {
			dev_log!(
				"update",

				"update: Air check failed, using native feed: {}",

				Why
			);

			return None;
		},
	};

	if !Answer.Error.is_empty() {
		return Some(json!({
			"error": Answer.Error,
			"type": "idle",
			"updateType": 1,
		}));
	}

	if !Answer.Available {
		return Some(json!({
			"notAvailable": true,
			"type": "idle",
			"updateType": 1,
		}));
	}

	let Version = Answer.Version.trim_start_matches('v').to_string();

	let Directory = Cache_Directory();

	if let Err(Error) = tokio::fs::create_dir_all(&Directory).await {
		return Some(json!({
			"error": format!(
				"update: cache directory {} unavailable: {Error}",

				Directory.display()
			),
			"type": "idle",
			"updateType": 1,
		}));
	}

	let Target = Directory.join(format!("update-{Version}.bin"));

	let Path = match Shared_Air::Download(
		Client,

		&Answer.DownloadURL,

		&Target,

		&Answer.Checksum,
	)
	.await
	{
		Ok(Path) => PathBuf::from(Path),

		Err(Why) => {
			return Some(json!({
				"error": Why,
				"type": "idle",
				"updateType": 1,
			}));
		},
	};

	let mut Signature_Path = Path.clone().into_os_string();

	Signature_Path.push(".sig");

	let Signature_Path = PathBuf::from(Signature_Path);

	if Answer.Signature.trim().is_empty() {
		let _ = std::fs::remove_file(&Signature_Path);
	} else if let Err(Error) =
		std::fs::write(&Signature_Path, Answer.Signature.trim())

	{
		let _ = std::fs::remove_file(&Path);

		let _ = std::fs::remove_file(&Signature_Path);

		return Some(json!({
			"error": format!(
				"update: signature sidecar {} unwritable: {Error}",

				Signature_Path.display()
			),
			"type": "idle",
			"updateType": 1,
		}));
	}

	if let Err(Why) = Verify_Installer(&Path) {
		let _ = std::fs::remove_file(&Path);

		let _ = std::fs::remove_file(&Signature_Path);

		return Some(json!({
			"error": Why,
			"type": "idle",
			"updateType": 1,
		}));
	}

	Some(json!({
		"explicit": true,
		"overwrite": false,
		"type": "downloaded",
		"update": {
			"path": Path.to_string_lossy(),
			"productVersion": Version,
			"timestamp": Value::Null,
			"url": Answer.DownloadURL,
			"version": Answer.Version,
		},
	}))
}

/// The declared byte size and the optional sidecar URLs of the selected asset.
///
/// All lookups compare the feed's original asset name exactly: `Name` is the
/// original-cased name returned by `Platform_Asset`, and each sidecar name is
/// that name with the suffix appended. A missing or differently-cased entry
/// yields a declared size of `0` (not declared) and no sidecar URL.
fn Asset_Details(
	Assets:&[Value],

	Name:&str,

	Sha256Name:&str,

	AscName:&str,

	SigName:&str,
) -> (u64, Option<String>, Option<String>, Option<String>) {

	let URL_Of = |Wanted:&str| {
		Assets
			.iter()
			.find(|Each| Each.get("name").and_then(Value::as_str) == Some(Wanted))
			.and_then(|Each| Each.get("url").and_then(Value::as_str))
			.map(str::to_string)
	};

	(
		Assets
			.iter()
			.find(|Each| Each.get("name").and_then(Value::as_str) == Some(Name))
			.and_then(|Each| Each.get("size").and_then(Value::as_u64))
			.unwrap_or(0),

		URL_Of(Sha256Name),

		URL_Of(AscName),

		URL_Of(SigName),
	)
}

#[cfg(test)]
mod Test {
	use serde_json::json;

	#[test]
	fn original_case_name_finds_declared_size_and_sidecars() {
		let Assets = vec![
			json!({
				"name": "Land_1.2.3_x64-setup.exe",
				"size": 4096,
				"url": "https://example.invalid/installer",
			}),

			json!({
				"name": "Land_1.2.3_x64-setup.exe.sha256",
				"size": 64,
				"url": "https://example.invalid/sha256",
			}),

			json!({
				"name": "Land_1.2.3_x64-setup.exe.asc",
				"size": 256,
				"url": "https://example.invalid/asc",
			}),

			json!({
				"name": "Land_1.2.3_x64-setup.exe.sig",
				"size": 128,
				"url": "https://example.invalid/sig",
			}),
		];

		let (Size, Sha256, Asc, Sig) = super::Asset_Details(
			&Assets,

			"Land_1.2.3_x64-setup.exe",

			"Land_1.2.3_x64-setup.exe.sha256",

			"Land_1.2.3_x64-setup.exe.asc",

			"Land_1.2.3_x64-setup.exe.sig",
		);

		assert_eq!(Size, 4096);

		assert_eq!(Sha256.as_deref(), Some("https://example.invalid/sha256"));

		assert_eq!(Asc.as_deref(), Some("https://example.invalid/asc"));

		assert_eq!(Sig.as_deref(), Some("https://example.invalid/sig"));
	}

	/// A lowercased asset name must never be used for the exact-name lookups:
	/// it would silently drop both the size check and the sidecars.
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
				"url": "https://example.invalid/sha256",
			}),

			json!({
				"name": "Land_1.2.3_x64-setup.exe.sig",
				"url": "https://example.invalid/sig",
			}),
		];

		let (Size, Sha256, Asc, Sig) = super::Asset_Details(
			&Assets,

			"land_1.2.3_x64-setup.exe",

			"land_1.2.3_x64-setup.exe.sha256",

			"land_1.2.3_x64-setup.exe.asc",

			"land_1.2.3_x64-setup.exe.sig",
		);

		assert_eq!(Size, 0);

		assert!(Sha256.is_none());

		assert!(Asc.is_none());

		assert!(Sig.is_none());
	}

	#[test]
	fn missing_sidecars_are_none() {
		let Assets = vec![json!({
			"name": "Land_1.2.3_x64-setup.exe",
			"size": 4096,
			"url": "https://example.invalid/installer",
		})];

		let (Size, Sha256, Asc, Sig) = super::Asset_Details(
			&Assets,

			"Land_1.2.3_x64-setup.exe",

			"Land_1.2.3_x64-setup.exe.sha256",

			"Land_1.2.3_x64-setup.exe.asc",

			"Land_1.2.3_x64-setup.exe.sig",
		);

		assert_eq!(Size, 4096);

		assert!(Sha256.is_none());

		assert!(Asc.is_none());

		assert!(Sig.is_none());
	}
}

use std::{
	cmp::Ordering,
	path::{Path, PathBuf},
	sync::Arc,
};

use serde_json::{Value, json};

#[cfg(feature = "AirIntegration")]
use Air::Vine::Generated::air::air_service_client::AirServiceClient;

use crate::{
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};

use super::Shared::Air as Shared_Air;

use super::Shared::{
	Cache::{
		Cache_Directory::Fn as Cache_Directory,
		Download_Asset::Fn as Download_Asset,
	},
	Contract::Current_Version::Fn as Current_Version,
	Installer::{
		Verify_Installer::Fn as Verify_Installer,
		Verify_Size::Fn as Verify_Size,
	},
	Version::{
		Compare_Version::Fn as Compare_Version,
		Latest_Release::Fn as Latest_Release,
		Platform_Asset::Fn as Platform_Asset,
	},
};
