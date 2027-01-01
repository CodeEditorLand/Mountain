//! # LibraryMountain::ExtensionManagement::VSIXInstaller::Verify::Signature_Manifest: `.signature.manifest` parsing
//!
//! ## Contract
//!
//! - `Fn(<Bytes>) -> Result<Struct, InstallError::ContractInstallError>`:
//!   parses the JSON document Microsoft's `vsce-sign generatemanifest` writes:
//!   `{ "package": { "size": u64, "digests": { "sha256": base64 } }, "entries":
//!   { "<base64 UTF-8 archive path>": { "size": u64, "digests": { "sha256":
//!   base64 } } } }`. Digests must decode to 32 bytes and are normalised to
//!   lowercase hex; entry keys must decode to non-empty UTF-8 paths without NUL
//!   bytes; entries are returned sorted by path.
//!
//! ## Limits
//!
//! - Only `sha256` is read from each `digests` object; other digest names are
//!   ignored. Duplicate JSON object keys are resolved by `serde_json` (last
//!   value wins) before this parser sees them; the manifest is covered by the
//!   CMS signature, so duplicate keys cannot change signed bytes.
//! - The parser validates shape only; digest comparisons live in
//!   `Signature_Package::Fn`.

/// One file entry recorded in a `.signature.manifest`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
	/// Decoded archive path, for example `extension/package.json`.
	pub Path: String,

	/// Recorded uncompressed size in bytes.
	pub Size: u64,

	/// Recorded lowercase hex SHA-256 of the entry bytes.
	pub SHA256: String,
}

/// Parsed `.signature.manifest`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerifySignature_Manifest {
	/// Recorded total VSIX file size in bytes.
	pub PackageSize: u64,

	/// Recorded lowercase hex SHA-256 of the whole VSIX file.
	pub PackageSHA256: String,

	/// File entries recorded in the manifest, sorted by path.
	pub Entries: Vec<Entry>,
}

/// Largest manifest this parser accepts; a real manifest is a few hundred
/// bytes per package entry.
const MAX_MANIFEST_BYTES: usize = 32 * 1024 * 1024;

fn Invalid(Reason: String) -> InstallError::ContractInstallError {
	InstallError::ContractInstallError::SignatureManifestInvalid(Reason)
}

/// Reads `digests.sha256` as standard base64 for exactly 32 bytes and returns
/// lowercase hex.
fn Digest_Hex(
	Value: Option<&Value>,

	What: &str,
) -> Result<String, InstallError::ContractInstallError> {
	let Digests = Value.and_then(Value::as_object).ok_or_else(|| {
		Invalid(format!("{What}: `digests` object is missing"))
	})?;

	let Decoded = STANDARD
		.decode(Digests.get("sha256").and_then(Value::as_str).ok_or_else(
			|| Invalid(format!("{What}: `digests.sha256` is missing")),
		)?)
		.map_err(|Error| {
			Invalid(format!("{What}: `digests.sha256` is not base64: {Error}"))
		})?;

	if Decoded.len() != 32 {
		return Err(Invalid(format!(
			"{What}: `digests.sha256` decodes to {} bytes, expected 32",
			Decoded.len()
		)));
	}

	Ok(Hosted::Hex::Fn(&Decoded))
}

/// Parses and validates `.signature.manifest` bytes.
///
/// # Errors
///
/// Returns `InstallError::ContractInstallError::SignatureManifestInvalid` for
/// empty or oversized input, non-JSON, a missing `package`/`entries` object, a
/// missing or non-integer `size`, a missing/non-base64/wrong-length SHA-256
/// digest, a non-base64 or non-UTF-8 entry key, a duplicate decoded path, or an
/// empty entry map.
pub fn Fn(
	Bytes: &[u8],
) -> Result<VerifySignature_Manifest, InstallError::ContractInstallError> {
	if Bytes.is_empty() {
		return Err(Invalid(String::from(".signature.manifest is empty")));
	}

	if Bytes.len() > MAX_MANIFEST_BYTES {
		return Err(Invalid(format!(
			".signature.manifest is {} bytes (limit {MAX_MANIFEST_BYTES})",
			Bytes.len()
		)));
	}

	let Root: Value = serde_json::from_slice(Bytes).map_err(|Error| {
		Invalid(format!(".signature.manifest is not JSON: {Error}"))
	})?;

	let Root = Root.as_object().ok_or_else(|| {
		Invalid(String::from(".signature.manifest root is not an object"))
	})?;

	let Package =
		Root.get("package").and_then(Value::as_object).ok_or_else(|| {
			Invalid(String::from(".signature.manifest has no `package` object"))
		})?;

	let PackageSize =
		Package.get("size").and_then(Value::as_u64).ok_or_else(|| {
			Invalid(String::from(
				"`package.size` is missing or not an unsigned integer",
			))
		})?;

	let PackageSHA256 = Digest_Hex(Package.get("digests"), "package")?;

	let Recorded =
		Root.get("entries").and_then(Value::as_object).ok_or_else(|| {
			Invalid(String::from(".signature.manifest has no `entries` object"))
		})?;

	let mut Entries = Vec::with_capacity(Recorded.len());

	let mut Seen: BBTreeSet<String> = BBTreeSet::new();

	for (Key, Value) in Recorded {
		let Path =
			String::from_utf8(STANDARD.decode(Key).map_err(|Error| {
				Invalid(format!("entry key `{Key}` is not base64: {Error}"))
			})?)
			.map_err(|_| {
				Invalid(format!("entry key `{Key}` does not decode to UTF-8"))
			})?;

		if Path.is_empty() || Path.contains('\0') {
			return Err(Invalid(format!(
				"entry key `{Key}` decodes to an empty or NUL-bearing path"
			)));
		}

		if !Seen.insert(Path.clone()) {
			return Err(Invalid(format!(
				"entry `{Path}` is recorded more than once"
			)));
		}

		let Fields = Value.as_object().ok_or_else(|| {
			Invalid(format!("entry `{Path}` is not an object"))
		})?;

		let Size =
			Fields.get("size").and_then(Value::as_u64).ok_or_else(|| {
				Invalid(format!("entry `{Path}` has no unsigned `size`"))
			})?;

		let SHA256 = Digest_Hex(Fields.get("digests"), &Path)?;

		Entries.push(Entry { Path, Size, SHA256 });
	}

	if Entries.is_empty() {
		return Err(Invalid(String::from(
			".signature.manifest records no entries",
		)));
	}

	Entries.sort_by(|Left, Right| Left.Path.cmp(&Right.Path));

	Ok(VerifySignature_Manifest { PackageSize, PackageSHA256, Entries })
}

use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde_json::Value;
use bbtree::unsync::BBTreeSet;

use crate::ExtensionManagement::VSIXInstaller::Contract::InstallError;
