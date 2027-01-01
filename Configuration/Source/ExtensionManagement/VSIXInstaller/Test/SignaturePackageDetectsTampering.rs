//! # LibraryMountain::ExtensionManagement::VSIXInstaller::Test::SignaturePackageDetectsTampering: SignaturePackageDetectsTampering

/// The manifest/package check accepts an exact match and reports a distinct
/// status for every tampering shape: whole-package digest mismatch, entry
/// digest mismatch, missing entry, unlisted entry and non-zip bytes.
#[test]
fn signature_package_accepts_match_and_detects_tampering() {

	let Package = Zip_Bytes(&[
		("extension/package.json", b"{}"),

		("extension/main.js", b"exports.x = 1;"),
	]);

	let Matching = Manifest_For(
		&Package,

		&[
			("extension/package.json", b"{}"),

			("extension/main.js", b"exports.x = 1;"),
		],
	);

	assert_eq!(
		Signature_Package::Fn(&Matching, &Package)
			.expect("exact match verifies"),

		2
	);

	// Any byte change to the package breaks the whole-package digest first.
	let mut Appended = Package.clone();

	Appended.push(0);

	assert!(matches!(
		Signature_Package::Fn(&Matching, &Appended),

		Err(InstallError::ContractInstallError::SignaturePackageMismatch(_))
	));

	// Same package bytes, manifest records a different package digest.
	let mut Wrong_Package_Digest = Matching.clone();

	Wrong_Package_Digest.PackageSHA256 = "00".repeat(32);

	assert!(matches!(
		Signature_Package::Fn(&Wrong_Package_Digest, &Package),

		Err(InstallError::ContractInstallError::SignaturePackageMismatch(_))
	));

	// Re-zipped package with changed content; the manifest's package digest is
	// refreshed but the entry digest still describes the old content.
	let Mutated = Zip_Bytes(&[
		("extension/package.json", b"{}"),

		("extension/main.js", b"exports.x = 2;"),
	]);

	assert!(matches!(
		Signature_Package::Fn(
			&Manifest_For(
				&Mutated,

				&[
					("extension/package.json", b"{}"),

					("extension/main.js", b"exports.x = 1;"),
				],
			),

			&Mutated
		),

		Err(InstallError::ContractInstallError::SignatureEntryTampered(_))
	));

	// Entry size differs from the manifest while the digest is recomputed for
	// the shorter content.
	let Wrong_Size = Manifest_For(
		&Mutated,

		&[
			("extension/package.json", b"{}"),

			("extension/main.js", b"exports.x = 2;"),
		],
	);

	let mut Wrong_Size = Wrong_Size;

	Wrong_Size.Entries[1].Size += 1;

	assert!(matches!(
		Signature_Package::Fn(&Wrong_Size, &Mutated),

		Err(InstallError::ContractInstallError::SignatureEntryTampered(_))
	));

	// Manifest lists an entry the package does not carry.
	let With_Extra = Manifest_For(
		&Mutated,

		&[
			("extension/package.json", b"{}"),

			("extension/main.js", b"exports.x = 2;"),

			("extension/missing.js", b"x"),
		],
	);

	assert!(matches!(
		Signature_Package::Fn(&With_Extra, &Mutated),

		Err(InstallError::ContractInstallError::SignatureEntryMissing(_))
	));

	// Package carries an entry the manifest does not cover.
	let Without_Main =
		Manifest_For(&Mutated, &[("extension/package.json", b"{}")]);

	assert!(matches!(
		Signature_Package::Fn(&Without_Main, &Mutated),

		Err(InstallError::ContractInstallError::SignatureEntryUnlisted(_))
	));

	// Package bytes that are not a zip at all.
	let Not_Zip = b"not a zip";

	assert!(matches!(
		Signature_Package::Fn(
			&Manifest_For(Not_Zip, &[("extension/package.json", b"{}")]),

			Not_Zip
		),

		Err(InstallError::ContractInstallError::ArchiveRead(_))
	));
}

fn Zip_Bytes(Entries:&[(&str, &[u8])]) -> Vec<u8> {

	let mut Writer = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));

	let Options = zip::write::SimpleFileOptions::default();

	for (Name, Content) in Entries {
		Writer.start_file(*Name, Options).expect("start zip entry");

		Writer.write_all(Content).expect("write zip entry");
	}

	Writer.finish().expect("finish zip").into_inner()
}

/// Standard base64 of the SHA-256 of `Bytes`, through the Hosted digest owner.
fn Digest_Base64(Bytes:&[u8]) -> String {

	STANDARD.encode(
		Hosted::Hex::Decode::Fn(&Hosted::Digest::Bytes::Fn(Bytes))
			.expect("digest hex decodes"),
	)
}

/// Builds a manifest whose package size/SHA-256 describe `Package` exactly and
/// whose entries record `Listed` (path + content the manifest claims).
fn Manifest_For(
	Package:&[u8],

	Listed:&[(&str, &[u8])],
) -> Signature_Manifest::VerifySignature_Manifest {

	let mut Entries = serde_json::Map::new();

	for (Path, Content) in Listed {
		Entries.insert(
			STANDARD.encode(Path.as_bytes()),

			json!({
				"digests": {"sha256": Digest_Base64(Content)},
				"size": Content.len(),
			}),
		);
	}

	let Document = json!({
		"entries": serde_json::Value::Object(Entries),
		"package": {
			"digests": {"sha256": Digest_Base64(Package)},
			"size": Package.len(),
		},
	});

	let Bytes = serde_json::to_vec(&Document).expect("serialise manifest");

	Signature_Manifest::Fn(&Bytes).expect("manifest parses")
}

use std::io::Write;

use base64::{Engine as _, engine::general_purpose::STANDARD};

use serde_json::json;

use crate::ExtensionManagement::VSIXInstaller::{
	Contract::InstallError,
	Verify::{Signature_Manifest, Signature_Package},
};
