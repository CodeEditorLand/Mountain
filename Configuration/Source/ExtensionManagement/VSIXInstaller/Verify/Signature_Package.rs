//! # LibraryMountain::ExtensionManagement::VSIXInstaller::Verify::Signature_Package: package checks against a signature manifest
//!
//! ## Contract
//!
//! - `Fn(<Manifest>, <PackageBytes>) -> Result<usize,
//!   InstallError::ContractInstallError>`: checks a VSIX byte image against a
//!   parsed `.signature.manifest`:
//!   1. the package size and SHA-256 equal `package.size` /
//!      `package.digests.sha256`;
//!   2. every manifest entry exists in the zip as a file, and its uncompressed
//!      size and SHA-256 equal the manifest's;
//!   3. every non-directory zip entry is listed in the manifest (so an extra
//!      file cannot ride along even if the package digest were somehow
//!      recomputed).
//!   Returns the number of verified manifest entries.
//!
//! ## Limits
//!
//! - The whole package is held in memory once by the caller; entry contents are
//!   streamed in 64 KiB chunks through `Hosted::Digest::Stream`.
//! - Directory entries in the zip are ignored for coverage (the official
//!   manifest generator records files only). Zip entries are compared by exact
//!   name; duplicate zip entry names resolve to the first match, while coverage
//!   sees each duplicate and still requires it to be listed.

use std::io::{self, Read};

use zip::ZipArchive;

use crate::ExtensionManagement::VSIXInstaller::{
	Contract::InstallError,
	Verify::Signature_Manifest,
};

/// Checks a VSIX byte image against its parsed signature manifest.
///
/// # Errors
///
/// Returns `SignaturePackageMismatch` when the package size or SHA-256 differs
/// from the manifest, `ArchiveRead` when the bytes are not a readable zip,
/// `SignatureEntryMissing` when a listed entry is absent or is a directory,
/// `SignatureEntryTampered` when a listed entry's size or SHA-256 differs or
/// cannot be read, and `SignatureEntryUnlisted` when the archive carries a
/// file entry the manifest does not list.
pub(in crate::ExtensionManagement::VSIXInstaller) fn Fn(
	Manifest: &Signature_Manifest::VerifySignature_Manifest,

	PackageBytes: &[u8],
) -> Result<usize, InstallError::ContractInstallError> {
	if PackageBytes.len() as u64 != Manifest.PackageSize {
		return Err(
			InstallError::ContractInstallError::SignaturePackageMismatch(
				format!(
					"manifest records {} bytes, package is {} bytes",
					Manifest.PackageSize,
					PackageBytes.len()
				),
			),
		);
	}

	let ActualPackageSHA256 = Hosted::Digest::Bytes::Fn(PackageBytes);

	if !ActualPackageSHA256.eq_ignore_ascii_case(&Manifest.PackageSHA256) {
		return Err(
			InstallError::ContractInstallError::SignaturePackageMismatch(
				format!(
					"manifest records sha256 {}, package is {}",
					Manifest.PackageSHA256, ActualPackageSHA256
				),
			),
		);
	}

	let mut Archive =
		ZipArchive::new(io::Cursor::new(PackageBytes)).map_err(|Error| {
			InstallError::ContractInstallError::ArchiveRead(format!(
				"VSIX is not a readable zip: {Error}"
			))
		})?;

	let mut Listed: BBTreeSet<&str> = BBTreeSet::new();

	let mut Verified = 0usize;

	for Entry in &Manifest.Entries {
		Listed.insert(Entry.Path.as_str());

		let mut ZipEntry = Archive.by_name(&Entry.Path).map_err(|_| {
			InstallError::ContractInstallError::SignatureEntryMissing(
				Entry.Path.clone(),
			)
		})?;

		if ZipEntry.is_dir() {
			return Err(
				InstallError::ContractInstallError::SignatureEntryMissing(
					format!(
						"{} is a directory in the archive but a file in the manifest",
						Entry.Path
					),
				),
			);
		}

		let mut Hasher = Hosted::Digest::Stream::DigestStream::New();

		let mut Total: u64 = 0;

		let mut Buffer = [0u8; 64 * 1024];

		loop {
			let Read = ZipEntry.read(&mut Buffer).map_err(|Error| {
				InstallError::ContractInstallError::SignatureEntryTampered(
					format!(
						"{}: archive entry is unreadable: {Error}",
						Entry.Path
					),
				)
			})?;

			if Read == 0 {
				break;
			}

			Total += Read as u64;

			Hasher.Update(&Buffer[..Read]);
		}

		let ActualSHA256 = Hasher.Finish();

		if Total != Entry.Size
			|| !ActualSHA256.eq_ignore_ascii_case(&Entry.SHA256)
		{
			return Err(
				InstallError::ContractInstallError::SignatureEntryTampered(
					format!(
						"{}: manifest records {} bytes / sha256 {}, archive has {} bytes / sha256 {}",
						Entry.Path,
						Entry.Size,
						Entry.SHA256,
						Total,
						ActualSHA256
					),
				),
			);
		}

		Verified += 1;
	}

	for Index in 0..Archive.len() {
		let ZipEntry = Archive.by_index(Index).map_err(|Error| {
			InstallError::ContractInstallError::ArchiveRead(format!(
				"archive entry {Index} is unreadable: {Error}"
			))
		})?;

		if ZipEntry.is_dir() {
			continue;
		}

		let Name = ZipEntry
			.name()
			.map_err(|Error| {
				InstallError::ContractInstallError::ArchiveRead(format!(
					"archive entry {Index} has no readable name: {Error}"
				))
			})?
			.to_string();

		if !Listed.contains(Name.as_str()) {
			return Err(
				InstallError::ContractInstallError::SignatureEntryUnlisted(
					Name,
				),
			);
		}
	}

	Ok(Verified)
}

use bbtree::unsync::BBTreeSet;
