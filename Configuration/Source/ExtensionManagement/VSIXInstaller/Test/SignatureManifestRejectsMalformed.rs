//! # LibraryMountain::ExtensionManagement::VSIXInstaller::Test::SignatureManifestRejectsMalformed: SignatureManifestRejectsMalformed

/// A manifest in the real `vsce-sign generatemanifest` shape parses with
/// decoded paths, normalised digests and entries sorted by path; malformed
/// shapes are refused with `SignatureManifestInvalid`.
#[test]
fn signature_manifest_parses_real_shape_and_rejects_malformed() {

	let Parsed =
		Signature_Manifest::Fn(&Valid_Bytes()).expect("valid manifest parses");

	assert_eq!(Parsed.PackageSize, 343);

	assert_eq!(Parsed.PackageSHA256, Hosted::Digest::Bytes::Fn(b"package"));

	assert_eq!(Parsed.Entries.len(), 2);

	// Sorted by decoded path: `extension/main.js` before
	// `extension/package.json`.
	assert_eq!(Parsed.Entries[0].Path, "extension/main.js");

	assert_eq!(Parsed.Entries[0].Size, 28);

	assert_eq!(Parsed.Entries[1].Path, "extension/package.json");

	assert_eq!(Parsed.Entries[1].Size, 60);

	assert_eq!(
		Parsed.Entries[1].SHA256,

		Hosted::Digest::Bytes::Fn(b"{\"publisher\":\"land-test\"}")
	);

	// Empty and non-JSON input.
	assert!(matches!(
		Signature_Manifest::Fn(&[]),

		Err(InstallError::ContractInstallError::SignatureManifestInvalid(_))
	));

	assert!(matches!(
		Signature_Manifest::Fn(b"not json"),

		Err(InstallError::ContractInstallError::SignatureManifestInvalid(_))
	));

	assert!(matches!(
		Signature_Manifest::Fn(b"[]"),

		Err(InstallError::ContractInstallError::SignatureManifestInvalid(_))
	));

	// Missing `package`, wrong `package.size`, missing/bad digests.
	let Cases:Vec<(&str, serde_json::Value)> = vec![
		("package", {
			let mut Bad = Base_Manifest();

			Bad.as_object_mut().expect("object").remove("package");

			Bad
		}),

		("package.size", {
			let mut Bad = Base_Manifest();

			Bad["package"]["size"] = json!("343");

			Bad
		}),

		("package.digests.sha256", {
			let mut Bad = Base_Manifest();

			Bad["package"]["digests"]["sha256"] = json!("not base64 !!!");

			Bad
		}),

		("package.digests.sha256 length", {
			let mut Bad = Base_Manifest();

			Bad["package"]["digests"]["sha256"] =
				json!(STANDARD.encode([0u8; 16]));

			Bad
		}),

		("package.digests", {
			let mut Bad = Base_Manifest();

			Bad["package"].as_object_mut().expect("object").remove("digests");

			Bad
		}),

		("entries", {
			let mut Bad = Base_Manifest();

			Bad.as_object_mut().expect("object").remove("entries");

			Bad
		}),

		("entry key base64", {
			let mut Bad = Base_Manifest();

			Bad["entries"]["!!! not base64 !!!"] = json!({
				"size": 1,
				"digests": {"sha256": Digest_Base64(b"x")},
			});

			Bad
		}),

		("entry key UTF-8", {
			let mut Bad = Base_Manifest();

			Bad["entries"][STANDARD.encode([0xFFu8, 0xFE]).as_str()] = json!({
				"size": 1,
				"digests": {"sha256": Digest_Base64(b"x")},
			});

			Bad
		}),

		("entry size", {
			let mut Bad = Base_Manifest();

			Bad["entries"]["ZXh0ZW5zaW9uL21haW4uanM="]["size"] = json!(-1);

			Bad
		}),

		("entry digest", {
			let mut Bad = Base_Manifest();

			Bad["entries"]["ZXh0ZW5zaW9uL21haW4uanM="]["digests"]["sha256"] =
				json!(STANDARD.encode([7u8; 31]));

			Bad
		}),

		("entry shape", {
			let mut Bad = Base_Manifest();

			Bad["entries"]["ZXh0ZW5zaW9uL21haW4uanM="] = json!("not an object");

			Bad
		}),

		("empty entries", {
			let mut Bad = Base_Manifest();

			Bad["entries"] = json!({});

			Bad
		}),
	];

	for (Label, Bad) in Cases {
		assert!(
			matches!(
				Signature_Manifest::Fn(
					&serde_json::to_vec(&Bad)
						.expect("serialise malformed manifest")
				),

				Err(InstallError::ContractInstallError::SignatureManifestInvalid(_))
			),

			"expected SignatureManifestInvalid for {Label}"
		);
	}

	// A duplicate decoded path cannot occur through a JSON object (keys are
	// unique strings); a second key that decodes to the same path can only
	// differ by base64 padding/whitespace, which STANDARD rejects or which
	// yields the same key. The parser's duplicate check stays as defence in
	// depth for future manifest encodings.
}

fn Digest(Text:&str) -> String { Digest_Base64(Text.as_bytes()) }

/// Standard base64 of the SHA-256 of `Bytes`, through the Hosted digest owner.
fn Digest_Base64(Bytes:&[u8]) -> String {

	STANDARD.encode(
		Hosted::Hex::Decode::Fn(&Hosted::Digest::Bytes::Fn(Bytes))
			.expect("digest hex decodes"),
	)
}

fn Base_Manifest() -> serde_json::Value {

	json!({
		"entries": {
			// base64("extension/main.js")
			"ZXh0ZW5zaW9uL21haW4uanM=": {
				"digests": {"sha256": Digest("exports.activate = () => {};")},
				"size": 28,
			},
			// base64("extension/package.json")
			"ZXh0ZW5zaW9uL3BhY2thZ2UuanNvbg==": {
				"digests": {"sha256": Digest("{\"publisher\":\"land-test\"}")},
				"size": 60,
			},
		},
		"package": {"digests": {"sha256": Digest("package")}, "size": 343},
	})
}

fn Valid_Bytes() -> Vec<u8> {

	serde_json::to_vec(&Base_Manifest()).expect("serialise valid manifest")
}

use base64::{Engine as _, engine::general_purpose::STANDARD};

use serde_json::json;

use crate::ExtensionManagement::VSIXInstaller::{
	Contract::InstallError,
	Verify::Signature_Manifest,
};
