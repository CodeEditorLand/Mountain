//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extension::ExtensionInstall::Test: install helper tests

/// Signature requests are recognised from a flag, a non-empty signature
/// field, a supplied archive field or any of their camel/Pascal variants in
/// either argument object.
#[test]
fn recognises_signature_verification_requests() {
	assert!(!Requests_Signature_Verification(&[]));

	assert!(!Requests_Signature_Verification(&[json!({})]));

	assert!(Requests_Signature_Verification(&[json!({
		"verifySignature": true
	})]));

	assert!(Requests_Signature_Verification(&[json!({
		"VerifySignature": true
	})]));

	assert!(Requests_Signature_Verification(&[json!({
		"signatureVerification": true
	})]));

	assert!(Requests_Signature_Verification(&[json!({
		"requireTrusted": true
	})]));

	assert!(Requests_Signature_Verification(&[json!({
		"RequireTrusted": true
	})]));

	assert!(Requests_Signature_Verification(&[json!({
		"requireSignature": true
	})]));

	assert!(Requests_Signature_Verification(&[json!({
		"RequireSignature": true
	})]));

	assert!(Requests_Signature_Verification(&[json!({
		"signature": "abc"
	})]));

	assert!(Requests_Signature_Verification(&[json!({
		"signature": { "algorithm": "rsa" }
	})]));

	assert!(!Requests_Signature_Verification(&[json!({
		"signature": "  "
	})]));

	assert!(!Requests_Signature_Verification(&[json!({
		"signature": {}
	})]));

	assert!(!Requests_Signature_Verification(&[json!({
		"verifySignature": false,
		"requireTrusted": false,
		"requireSignature": false
	})]));

	assert!(Requests_Signature_Verification(&[json!({
		"signatureArchivePath": "signed.signature.zip"
	})]));

	assert!(Requests_Signature_Verification(&[json!({
		"SignatureArchive": "signed.signature.zip"
	})]));

	assert!(Requests_Signature_Verification(&[json!({
		"signatureArchivePath": ""
	})]));

	assert!(Requests_Signature_Verification(&[
		json!("C:/cache/extension.vsix"),
		json!({ "verifySignature": true }),
	]));

	assert!(!Requests_Signature_Verification(&[
		json!("C:/cache/extension.vsix"),
		json!({ "signatureArchivePath": null }),
	]));
}

/// The archive path is read from `signatureArchivePath`/`signatureArchive`
/// in camelCase or PascalCase, from either argument object, including a
/// nested `{ path }` value; blank, null and non-object values yield `None`.
#[test]
fn reads_signature_archive_path_from_camel_and_pascal_fields() {
	assert_eq!(
		Signature_Archive_Path(&[json!({
			"signatureArchivePath": "signed.signature.zip"
		})]),
		Some(PathBuf::from("signed.signature.zip"))
	);

	assert_eq!(
		Signature_Archive_Path(&[json!({
			"SignatureArchivePath": "pascal-path.signature.zip"
		})]),
		Some(PathBuf::from("pascal-path.signature.zip"))
	);

	assert_eq!(
		Signature_Archive_Path(&[json!({
			"signatureArchive": "camel.signature.zip"
		})]),
		Some(PathBuf::from("camel.signature.zip"))
	);

	assert_eq!(
		Signature_Archive_Path(&[json!({
			"SignatureArchive": "pascal.signature.zip"
		})]),
		Some(PathBuf::from("pascal.signature.zip"))
	);

	assert_eq!(
		Signature_Archive_Path(&[
			json!("C:/cache/extension.vsix"),
			json!({ "signatureArchivePath": "options.signature.zip" }),
		]),
		Some(PathBuf::from("options.signature.zip"))
	);

	assert_eq!(
		Signature_Archive_Path(&[json!({
			"signatureArchive": { "path": "nested.signature.zip" }
		})]),
		Some(PathBuf::from("nested.signature.zip"))
	);

	assert_eq!(
		Signature_Archive_Path(&[json!({ "signatureArchivePath": "   " })]),
		None
	);

	assert_eq!(
		Signature_Archive_Path(&[json!({ "signatureArchive": null })]),
		None
	);

	assert_eq!(Signature_Archive_Path(&[json!("plain.vsix")]), None);
}

/// The plan skips signature work only when neither a flag nor an archive is
/// present; an archive always triggers verification; flags without a usable
/// archive fall back to the single-path refusal; `requireTrusted` upgrades an
/// archive verification to the strict variant.
#[test]
fn decides_signature_plan_for_requests_and_archives() {
	assert_eq!(Signature_Plan(&[]), Plan::Skip);

	assert_eq!(Signature_Plan(&[json!("extension.vsix")]), Plan::Skip);

	assert_eq!(Signature_Plan(&[json!({})]), Plan::Skip);

	assert_eq!(
		Signature_Plan(&[json!({
			"verifySignature": false,
			"requireTrusted": false,
			"requireSignature": false
		})]),
		Plan::Skip
	);

	assert_eq!(
		Signature_Plan(&[json!({ "verifySignature": true })]),
		Plan::SinglePath
	);

	assert_eq!(
		Signature_Plan(&[json!({ "VerifySignature": true })]),
		Plan::SinglePath
	);

	assert_eq!(
		Signature_Plan(&[json!({ "signatureVerification": true })]),
		Plan::SinglePath
	);

	assert_eq!(
		Signature_Plan(&[json!({ "requireSignature": true })]),
		Plan::SinglePath
	);

	assert_eq!(
		Signature_Plan(&[json!({ "RequireSignature": true })]),
		Plan::SinglePath
	);

	assert_eq!(
		Signature_Plan(&[json!({ "requireTrusted": true })]),
		Plan::SinglePath
	);

	assert_eq!(
		Signature_Plan(&[json!({ "signature": "abc" })]),
		Plan::SinglePath
	);

	assert_eq!(
		Signature_Plan(&[
			json!("C:/cache/extension.vsix"),
			json!({ "verifySignature": true }),
		]),
		Plan::SinglePath
	);

	assert_eq!(
		Signature_Plan(&[json!({ "signatureArchivePath": "" })]),
		Plan::SinglePath
	);

	assert_eq!(
		Signature_Plan(&[json!({
			"signatureArchivePath": "signed.signature.zip"
		})]),
		Plan::Archive(PathBuf::from("signed.signature.zip"))
	);

	assert_eq!(
		Signature_Plan(&[
			json!("C:/cache/extension.vsix"),
			json!({ "signatureArchivePath": "signed.signature.zip" }),
		]),
		Plan::Archive(PathBuf::from("signed.signature.zip"))
	);

	assert_eq!(
		Signature_Plan(&[json!({
			"signatureArchive": "signed.signature.zip",
			"verifySignature": true
		})]),
		Plan::Archive(PathBuf::from("signed.signature.zip"))
	);

	assert_eq!(
		Signature_Plan(&[json!({
			"signatureArchive": "signed.signature.zip",
			"requireSignature": true
		})]),
		Plan::Archive(PathBuf::from("signed.signature.zip"))
	);

	assert_eq!(
		Signature_Plan(&[json!({
			"signatureArchive": "signed.signature.zip",
			"requireTrusted": true
		})]),
		Plan::RequireTrusted(PathBuf::from("signed.signature.zip"))
	);

	assert_eq!(
		Signature_Plan(&[json!({
			"SignatureArchivePath": "pascal.signature.zip",
			"RequireTrusted": true
		})]),
		Plan::RequireTrusted(PathBuf::from("pascal.signature.zip"))
	);

	assert_eq!(
		Signature_Plan(&[
			json!("C:/cache/extension.vsix"),
			json!({
				"SignatureArchive": "options.signature.zip",
				"RequireTrusted": true
			}),
		]),
		Plan::RequireTrusted(PathBuf::from("options.signature.zip"))
	);

	assert_eq!(
		Signature_Plan(&[json!({
			"signatureArchive": "signed.signature.zip",
			"verifySignature": false
		})]),
		Plan::Archive(PathBuf::from("signed.signature.zip"))
	);
}

/// Only `requireTrusted` selects the strict trusted-signer variant.
#[test]
fn requires_trusted_signer_only_for_require_trusted_flag() {
	assert!(!Requires_Trusted_Signer(&[]));

	assert!(!Requires_Trusted_Signer(&[json!({
		"requireTrusted": false
	})]));

	assert!(!Requires_Trusted_Signer(&[json!({
		"requireSignature": true
	})]));

	assert!(!Requires_Trusted_Signer(&[json!({
		"verifySignature": true
	})]));

	assert!(Requires_Trusted_Signer(&[json!({
		"requireTrusted": true
	})]));

	assert!(Requires_Trusted_Signer(&[json!({
		"RequireTrusted": true
	})]));

	assert!(Requires_Trusted_Signer(&[
		json!("C:/cache/extension.vsix"),
		json!({ "requireTrusted": true }),
	]));
}

/// Every new signature `InstallError` variant maps to a refused install with
/// its original detail plus an actionable hint; the install-step mapper keeps
/// the same message for signature variants and the existing prefix otherwise.
#[test]
fn maps_every_signature_install_error_to_actionable_refusal() {
	let Cases: Vec<(InstallError::ContractInstallError, &str)> = vec![
		(
			InstallError::ContractInstallError::SignatureArchiveRequired(
				"C:/cache/extension.vsix".to_string(),
			),
			"signatureArchivePath",
		),
		(
			InstallError::ContractInstallError::SignatureArchiveInvalid(
				"not a zip".to_string(),
			),
			"vsce-sign",
		),
		(
			InstallError::ContractInstallError::SignatureManifestMissing(
				"missing".to_string(),
			),
			".signature.manifest",
		),
		(
			InstallError::ContractInstallError::SignatureManifestInvalid(
				"bad".to_string(),
			),
			".signature.manifest",
		),
		(
			InstallError::ContractInstallError::SignatureMissing(
				"missing".to_string(),
			),
			".signature.p7s",
		),
		(
			InstallError::ContractInstallError::SignatureInvalid(
				"bad cms".to_string(),
			),
			".signature.p7s",
		),
		(
			InstallError::ContractInstallError::SignatureUnsupported(
				"ecdsa".to_string(),
			),
			".signature.p7s",
		),
		(
			InstallError::ContractInstallError::SignaturePackageMismatch(
				"size".to_string(),
			),
			"do not match the signed manifest",
		),
		(
			InstallError::ContractInstallError::SignatureEntryMissing(
				"a.js".to_string(),
			),
			"do not match the signed manifest",
		),
		(
			InstallError::ContractInstallError::SignatureEntryTampered(
				"b.js".to_string(),
			),
			"do not match the signed manifest",
		),
		(
			InstallError::ContractInstallError::SignatureEntryUnlisted(
				"c.js".to_string(),
			),
			"do not match the signed manifest",
		),
		(
			InstallError::ContractInstallError::SignatureUntrusted(
				"no anchor".to_string(),
			),
			"requireTrusted",
		),
	];

	for (Error, Expected) in &Cases {
		let Message = Signature_Error_Message(Error);

		assert!(Message.starts_with(
			"extensions:install signature verification refused: "
		));

		assert!(Message.contains(Error.to_string().as_str()));

		assert!(Message.contains(*Expected));

		assert_eq!(Install_Error_Message(Error), Message);
	}

	let Missing = InstallError::ContractInstallError::SourceMissing(
		PathBuf::from("missing.signature.zip"),
	);

	let MissingMessage = Signature_Error_Message(&Missing);

	assert!(
		MissingMessage
			.starts_with("extensions:install signature verification refused: ")
	);

	assert!(MissingMessage.contains("missing.signature.zip"));

	assert!(MissingMessage.contains("does not exist"));

	let Other = InstallError::ContractInstallError::SourceMissing(
		PathBuf::from("missing.vsix"),
	);

	assert_eq!(
		Install_Error_Message(&Other),
		format!("extensions:install failed: {Other}")
	);
}

use std::path::PathBuf;

use serde_json::json;

use crate::ExtensionManagement::VSIXInstaller::Contract::InstallError;
use super::{
	Install_Error_Message::Fn as Install_Error_Message,
	Requests_Signature_Verification::Fn as Requests_Signature_Verification,
	Requires_Trusted_Signer::Fn as Requires_Trusted_Signer,
	Signature_Archive_Path::Fn as Signature_Archive_Path,
	Signature_Error_Message::Fn as Signature_Error_Message,
	Signature_Plan::{Fn as Signature_Plan, Plan},
};
