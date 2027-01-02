//! # LibraryMountain::ExtensionManagement::Gallery::API::Download::Download_With_Options: Download_With_Options

/// Platform-aware download with pre-release and `engines.vscode`
/// compatibility filters. See `Download`. A registry-published signature
/// archive is fetched and verified against the staged VSIX (when
/// `Options.VerifySignature` is true and the selected metadata names one)
/// before the cache write commits. The cache write is staged through a
/// hidden sibling temp file; when replacing an existing cache file fails on
/// the direct rename (Windows), the previous file is moved to a hidden backup
/// and restored if the new file cannot be renamed into place.
///
/// # Errors
///
/// Same as `Download`, plus a checksum mismatch error when the registry
/// publishes a SHA-256 for the selected version and the downloaded bytes do
/// not match it, and a signature archive fetch/stage/verification error when
/// the registry publishes a signature archive that cannot be verified.
pub async fn Fn(
	Identifier: &str,

	Version: &str,

	TargetPlatform: &str,

	Options: &Query_Options::OptionsQuery_Options,
) -> Result<Value, String> {
	let Trimmed = Identifier.trim();

	let (Publisher, Name) = match Trimmed.split_once('.') {
		Some(Pair) => Pair,

		None => {
			return Err(format!(
				"gallery: download needs a `publisher.name` identifier (got \
				 `{Identifier}`)"
			));
		},
	};

	if !Hosted::ExtensionCompatibility::TargetPlatform::Is_Safe_Registry_Segment::Fn(Publisher)

		|| !Hosted::ExtensionCompatibility::TargetPlatform::Is_Safe_Registry_Segment::Fn(Name)

	{
		return Err(format!(
			"gallery: unsafe extension identifier `{Identifier}`"
		));
	}

	let Requested_Version = Version.trim();

	if !Requested_Version.is_empty()

		&& !Hosted::ExtensionCompatibility::TargetPlatform::Is_Safe_Registry_Segment::Fn(
			Requested_Version,
		) {
		return Err(format!(
			"gallery: unsafe version `{Requested_Version}` for `{Identifier}`"
		));
	}

	let MetaURL = match Requested_Version.is_empty() {
		true => {
			format!(
				"{}/{Publisher}/{Name}/latest",
				Common::Probe::Gallery::Service()
			)
		},

		false => {
			format!(
				"{}/{Publisher}/{Name}/{Requested_Version}",
				Common::Probe::Gallery::Service()
			)
		},
	};

	let Requested_Platform =
		Hosted::ExtensionCompatibility::TargetPlatform::Preferred_Platform::Fn(
			TargetPlatform,
		);

	// A platform-specific-only extension can answer the generic endpoint with
	// a non-success status or a transport error; try the platform-qualified
	// endpoint before giving up so the real status is reported either way.
	let mut Metadata_Error: Option<String> = None;

	let mut Response = match Send_With_Retry::Fn(&MetaURL).await {
		Ok(Response) => Some(Response),

		Err(Error) => {
			Metadata_Error = Some(Error);

			None
		},
	};

	let Needs_Fallback = match &Response {
		Some(Response) => !Response.status().is_success(),

		None => true,
	};

	if Needs_Fallback && Requested_Platform != "universal" {
		let PlatformURL = match Requested_Version.is_empty() {
			true => {
				format!(
					"{}/{Publisher}/{Name}/{Requested_Platform}/latest",
					Common::Probe::Gallery::Service()
				)
			},

			false => {
				format!(
					"{}/{Publisher}/{Name}/{Requested_Platform}/{Requested_Version}",
					Common::Probe::Gallery::Service()
				)
			},
		};

		match Send_With_Retry::Fn(&PlatformURL).await {
			Ok(Retry) if Retry.status().is_success() => {
				Response = Some(Retry);
			},

			Ok(Retry) => {
				if Response.is_none() {
					Metadata_Error = Some(format!(
						"platform metadata answered {} at {PlatformURL}",
						Retry.status()
					));
				}
			},

			Err(Error) => {
				if Response.is_none() {
					Metadata_Error = Some(Error);
				}
			},
		}
	}

	let Response = match Response {
		Some(Response) if Response.status().is_success() => Response,

		Some(Response) => {
			return Err(format!(
				"gallery: metadata answered {} for `{Identifier}` at {MetaURL}",
				Response.status()
			));
		},

		None => {
			return Err(format!(
				"gallery: metadata request failed for `{Identifier}`: {}",
				Metadata_Error.unwrap_or_default()
			));
		},
	};

	let Meta = match Select_Compatible_Body::Fn(
		{
			let Eliminated: Value = Response.json().await.map_err(|Error| {
				format!(
					"gallery: metadata unreadable for `{Identifier}` at \
					 {MetaURL}: {Error}"
				)
			})?;

			Eliminated
		},
		Publisher,
		Name,
		&Requested_Platform,
		Options,
	)
	.await
	{
		Some(Meta) => Meta,

		None => {
			return Err(format!(
				"gallery: no version of `{Identifier}` satisfies the requested \
				 pre-release/compatibility constraints"
			));
		},
	};

	let (DownloadURL, Platform) = Select_Download::Fn(&Meta, TargetPlatform)
		.map_err(|Error| format!("{Error} for `{Identifier}`"))?;

	let Download_Parsed = url::Url::parse(&DownloadURL).map_err(|Error| {
		format!("gallery: invalid download URL for `{Identifier}`: {Error}")
	})?;

	if !matches!(Download_Parsed.scheme(), "https" | "http") {
		return Err(format!(
			"gallery: refusing non-HTTP download URL for `{Identifier}` \
			 (scheme `{}`)",
			Download_Parsed.scheme()
		));
	}

	let Resolved = Meta
		.get("version")
		.and_then(Value::as_str)
		.unwrap_or(Requested_Version)
		.to_string();

	if Resolved.is_empty()

		|| !Hosted::ExtensionCompatibility::TargetPlatform::Is_Safe_Registry_Segment::Fn(&Resolved)

	{
		return Err(format!(
			"gallery: unsafe resolved version for `{Identifier}`"
		));
	}

	dev_log!(
		"extensions",
		"gallery: downloading `{Identifier}` v{Resolved} platform={Platform} \
		 from {}",
		Download_Parsed.host_str().unwrap_or(Download_Parsed.as_str())
	);

	let Download_Response =
		Send_With_Retry::Fn(&DownloadURL).await.map_err(|Error| {
			format!(
				"gallery: download request failed for `{Identifier}` \
				 v{Resolved}: {Error}"
			)
		})?;

	let Download_Status = Download_Response.status();

	let Content_Type = Download_Response
		.headers()
		.get(reqwest::header::CONTENT_TYPE)
		.and_then(|Header| Header.to_str().ok())
		.unwrap_or("")
		.to_string();

	let Preview = |Text: &str| -> String {
		let Clean: String = Text
			.chars()
			.map(|Character| {
				match Character.is_control() {
					true => ' ',

					false => Character,
				}
			})
			.collect();

		let Trimmed = Clean.trim();

		let Mut = Trimmed.chars().take(240).collect::<String>();

		match Trimmed.chars().count() > 240 {
			true => format!("{Mut}..."),

			false => Mut,
		}
	};

	if !Download_Status.is_success() {
		let Body = Download_Response.text().await.unwrap_or_default();

		return Err(format!(
			"gallery: download for `{Identifier}` v{Resolved} answered \
			 {Download_Status} (content-type `{Content_Type}`): {}",
			Preview(&Body)
		));
	}

	let Bytes = Download_Response.bytes().await.map_err(|Error| {
		format!(
			"gallery: download body unreadable for `{Identifier}` \
			 v{Resolved}: {Error:#}"
		)
	})?;

	if Bytes.is_empty() {
		return Err(format!(
			"gallery: download for `{Identifier}` v{Resolved} returned an \
			 empty body (content-type `{Content_Type}`)"
		));
	}

	if !(Bytes.starts_with(b"PK\x03\x04")
		|| Bytes.starts_with(b"PK\x05\x06")
		|| Bytes.starts_with(b"PK\x07\x08"))
	{
		let Body = String::from_utf8_lossy(&Bytes[..Bytes.len().min(512)]);

		return Err(format!(
			"gallery: download for `{Identifier}` v{Resolved} is not a \
			 VSIX/ZIP archive ({} bytes, content-type `{Content_Type}`): {}",
			Bytes.len(),
			Preview(&Body)
		));
	}

	match Published_SHA256::Fn(&Meta, &DownloadURL).await {
		Some(Expected) => {
			let Actual = SHA256_Hex::Fn(&Bytes);

			if !Actual.eq_ignore_ascii_case(&Expected) {
				return Err(format!(
					"gallery: checksum mismatch for `{Identifier}` \
					 v{Resolved}: expected {Expected}, got {Actual}"
				));
			}

			dev_log!(
				"extensions",
				"gallery: verified SHA-256 for `{Identifier}` v{Resolved}: \
				 {Actual}"
			);
		},

		None => {
			dev_log!(
				"extensions",
				"warn: gallery: no published SHA-256 for `{Identifier}` \
				 v{Resolved}; {} downloaded bytes were not digest-verified",
				Bytes.len()
			);
		},
	}

	let Directory =
		crate::IPC::WindServiceHandlers::Shared::Utilities::Path::FiddeeRoot::Fn()
			.join("cache")
			.join("extensions");

	M!((tokio::fs::create_dir_all(&Directory)
		.await) |> Context("gallery: cache directory failed"))?;

	let Suffix = match Platform.as_str() {
		"universal" | "" | "undefined" => String::new(),

		Other => format!("@{Other}"),
	};

	let FileName = format!("{Publisher}.{Name}-{Resolved}{Suffix}.vsix");

	let Target: PathBuf = Directory.join(&FileName);

	let Temp = Directory.join(format!(".{FileName}.{}.tmp", Unique::Fn()));

	if let Err(Error) = tokio::fs::write(&Temp, &Bytes).await {
		let _ = tokio::fs::remove_file(&Temp).await;

		return Err(format!(
			"gallery: writing {} failed: {Error}",
			Temp.display()
		));
	}

	// A registry-published MSIX signature archive (`.sigzip`) is verified
	// against the staged VSIX before it becomes the cache entry. Mirror the
	// upstream downloader: an unsigned package stays acceptable (logged), a
	// signed package whose archive fails to fetch or verify is refused and its
	// staged VSIX is removed. Signer trust is not asserted here; the report is
	// integrity-only and trust remains the install `requireTrusted` policy.
	let (Signature_URL, _) =
		crate::ExtensionManagement::Gallery::Version::Candidate::Version_Assets::Fn(
			&Meta,
		);

	if Options.VerifySignature {
		if Signature_URL.is_empty() {
			dev_log!(
				"extensions",
				"warn: gallery: no published signature archive for `{Identifier}` \
				 v{Resolved}; the downloaded VSIX is not signature-verified"
			);
		} else if let Err(Why) = super::Verify_Signature::Fn(
			&Temp,
			&Signature_URL,
			&Directory,
			&FileName,
			Identifier,
			&Resolved,
		)
		.await
		{
			let _ = tokio::fs::remove_file(&Temp).await;

			return Err(Why);
		}
	} else {
		dev_log!(
			"extensions",
			"gallery: signature verification skipped by the caller for \
			 `{Identifier}` v{Resolved}"
		);
	}

	if let Err(First) = tokio::fs::rename(&Temp, &Target).await {
		// Windows refuses to rename onto an existing file; replace the cache
		// file once. Move the previous file to a hidden sibling backup first
		// (instead of deleting it), then put the new file in place; restore
		// the backup if the second rename fails so a failed replace never
		// leaves the cache empty.
		let Backup =
			Directory.join(format!(".{FileName}.{}.backup", Unique::Fn()));

		let Had_Previous = match tokio::fs::rename(&Target, &Backup).await {
			Ok(()) => true,

			Err(Error) if Error.kind() == std::io::ErrorKind::NotFound => false,

			Err(Error) => {
				let _ = tokio::fs::remove_file(&Temp).await;

				return Err(format!(
					"gallery: moving previous {} aside failed: {First}; backup: {Error}",
					Target.display()
				));
			},
		};

		if let Err(Second) = tokio::fs::rename(&Temp, &Target).await {
			let mut Rollback: Option<String> = None;

			if Had_Previous {
				if let Err(Error) = tokio::fs::rename(&Backup, &Target).await {
					Rollback = Some(format!(
						"; restoring backup {} failed: {Error}",
						Backup.display()
					));
				}
			}

			let _ = tokio::fs::remove_file(&Temp).await;

			return Err(format!(
				"gallery: writing {} failed: {First}; retry: {Second}{}",
				Target.display(),
				Rollback.unwrap_or_default()
			));
		}

		if Had_Previous {
			// Best effort: a stale hidden backup is not a cache entry and the
			// next successful download does not depend on it.
			let _ = tokio::fs::remove_file(&Backup).await;
		}
	}

	dev_log!(
		"extensions",
		"gallery: cached `{Identifier}` v{Resolved} ({} bytes) at {}",
		Bytes.len(),
		Target.display()
	);

	Ok(crate::VSCode::base::common::uri::URI::file::Fn(
		Target.to_string_lossy().to_string(),
	))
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

use crate::{
	ExtensionManagement::Gallery::{
		API::Download::{Published_SHA256, SHA256_Hex},
		Options::Query_Options,
		Transport::{Select_Compatible_Body, Send_With_Retry, Unique},
		Version::Shape::Select_Download,
	},
	dev_log,
};
