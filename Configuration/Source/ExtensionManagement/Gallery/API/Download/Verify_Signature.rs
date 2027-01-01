//! # LibraryMountain::ExtensionManagement::Gallery::API::Download::Verify_Signature: verify a downloaded signature archive

/// Fetches the registry-published `.signature.zip` for the staged VSIX, writes
/// it beside the VSIX as a hidden temp file, runs
/// `VSIXInstaller::Verify::Verify_Signature_Archive::Fn` over the staged VSIX
/// and the archive, removes the archive temp, and returns `Ok(())` only when
/// the CMS signature and every manifest digest verified.
///
/// # Errors
///
/// Returns an error naming `Identifier` and `Resolved` for a non-HTTP URL, a
/// failed/unsuccessful archive request, a body that is not a ZIP archive, a
/// write failure, or any `Verify_Signature_Archive` failure. The caller owns
/// the staged VSIX and removes it on error.
pub(in crate::ExtensionManagement::Gallery) async fn Fn(
	VSIXPath: &Path,

	Signature_URL: &str,

	Directory: &Path,

	File_Name: &str,

	Identifier: &str,

	Resolved: &str,
) -> Result<(), String> {
	let Parsed = url::Url::parse(Signature_URL).map_err(|Error| {
		format!(
			"gallery: invalid signature archive URL for `{Identifier}`: \
			 {Error}"
		)
	})?;

	if !matches!(Parsed.scheme(), "https" | "http") {
		return Err(format!(
			"gallery: refusing non-HTTP signature archive URL for \
			 `{Identifier}` (scheme `{}`)",
			Parsed.scheme()
		));
	}

	let Response =
		Send_With_Retry::Fn(Signature_URL).await.map_err(|Error| {
			format!(
				"gallery: signature archive request failed for `{Identifier}` \
			 v{Resolved}: {Error}"
			)
		})?;

	if !Response.status().is_success() {
		return Err(format!(
			"gallery: signature archive for `{Identifier}` v{Resolved} \
			 answered {}",
			Response.status()
		));
	}

	let Bytes = Response.bytes().await.map_err(|Error| {
		format!(
			"gallery: signature archive unreadable for `{Identifier}` \
			 v{Resolved}: {Error:#}"
		)
	})?;

	if !(Bytes.starts_with(b"PK\x03\x04")
		|| Bytes.starts_with(b"PK\x05\x06")
		|| Bytes.starts_with(b"PK\x07\x08"))
	{
		return Err(format!(
			"gallery: signature archive for `{Identifier}` v{Resolved} is \
			 not a ZIP archive ({} bytes)",
			Bytes.len()
		));
	}

	let Archive =
		Directory.join(format!(".{File_Name}.{}.sigzip.tmp", Unique::Fn()));

	if let Err(Error) = tokio::fs::write(&Archive, &Bytes).await {
		let _ = tokio::fs::remove_file(&Archive).await;

		return Err(format!(
			"gallery: writing signature archive {} failed: {Error}",
			Archive.display()
		));
	}

	let Outcome =
		crate::ExtensionManagement::VSIXInstaller::Verify::Verify_Signature_Archive::Fn(
			VSIXPath,

			&Archive,
		);

	let _ = tokio::fs::remove_file(&Archive).await;

	let Report = Outcome.map_err(|Error| {
		format!(
			"gallery: signature verification failed for `{Identifier}` \
			 v{Resolved}: {Error}"
		)
	})?;

	dev_log!(
		"extensions",
		"gallery: verified signature integrity for `{Identifier}` v{Resolved}: \
		 signer='{}' certificateValid={} entries={} trust={:?}",
		Report.SignerSubject,
		Report.SignerCertificateValid,
		Report.VerifiedEntries,
		Report.Trust
	);

	Ok(())
}

use std::path::Path;

use crate::{
	ExtensionManagement::Gallery::Transport::{Send_With_Retry, Unique},
	dev_log,
};
