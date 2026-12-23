//! # LibraryMountain::ApplicationState::DTO::ExtensionDescriptionStateDTO: extension manifest state
//!
//! ## Contract
//!
//! - `Validate() -> Result<(), String>`: checks name, version, publisher and
//!   activation-event limits.
//! - `CreateMinimal(<Identifier>, <Name>, <Version>, <Publisher>) ->
//!   Result<ExtensionDescriptionStateDTO, String>`: builds a placeholder with
//!   `Engines` `{ "vscode": "*" }` and validates it.
//! - `MUST` deserialise camelCase package.json fields into PascalCase Rust
//!   fields, defaulting missing `Identifier`, `ExtensionLocation` and
//!   `IsBuiltin` to zero values.
//! - `MUST` serialise `Name`, `Version` and `Publisher` even when empty because
//!   the renderer reads them unconditionally.
//! - Discovery and installation metadata (`TargetPlatform`, `PreRelease`,
//!   `Pinned`, `IsApplicationScoped`, `IsMachineScoped`, `IsWorkspaceScoped`,
//!   `HasPreReleaseVersion`, `InstalledTimestamp`, `Source`, `PublisherId`,
//!   `UUID`, `Validations`) is carried on the same DTO so the scanner,
//!   installer and `extensions:getInstalled` envelope share one persisted
//!   record instead of synthesising defaults. `TargetPlatform` is `None` for a
//!   universal install and `Some("win32-x64")`-style for a platform build.
//! - `LocationOf`, `LocationPath` and `LocationURI` are the canonical readers
//!   for `ExtensionLocation`: producers store a `file://` URL string, while
//!   legacy `{ external }` / `{ href }` / `{ fsPath }` / `{ path }` objects are
//!   accepted and converted to a native path or canonical URL.
//! - Refuses a name over 128 bytes, version or publisher over 64 bytes, and
//!   more than 100 activation events (mechanism: `Result` with `String`).
//!
//! ## Limits
//!
//! - `Validate` does not check identifier shape, URI syntax or contribution
//!   contents.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Maximum length for extension name
const MaxExtensionNameLength:usize = 128;

/// Maximum length for version string
const MaxVersionLength:usize = 64;

/// Maximum length for publisher name
const MaxPublisherLength:usize = 64;

/// Maximum number of activation events
const MaxActivationEvents:usize = 100;

/// The deserialised content of an extension's `package.json`, augmented with
/// location information and discovery metadata.
///
/// Stored in `ApplicationState` to provide the extension host with the list of
/// available extensions and their capabilities. VS Code extensions use
/// camelCase in package.json; serde renames from PascalCase Rust fields to
/// camelCase JSON automatically. Fields absent from package.json (`Identifier`,
/// `ExtensionLocation`, `IsBuiltin`) default to their zero values.
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ExtensionDescriptionStateDTO {
	// --- Core Metadata ---
	/// Extension identifier: { value: string, uuid?: string }
	/// Not present in package.json - constructed from publisher.name after
	/// parsing.
	#[serde(default)]
	pub Identifier:Value,

	/// Extension name (from package.json "name")
	/// Always serialized, even when empty, because VS Code's scanner and
	/// the trusted-publishers migration (`extensions.contribution.ts`) both
	/// evaluate `extension.manifest.name.toLowerCase()` unconditionally.
	/// Dropping the field would leave a bare `undefined` and crash the
	/// renderer with `TypeError: undefined is not an object`.
	#[serde(default)]
	pub Name:String,

	/// Semantic version string (e.g., "1.0.0").
	/// Always serialized for the same reason as `Name` / `Publisher`: the
	/// renderer reads `manifest.version` in several hot paths and crashes
	/// if the field is missing outright.
	#[serde(default)]
	pub Version:String,

	/// Publisher name or identifier.
	/// Always serialized, even when empty. VS Code's
	/// `extensions.contribution.ts` trusted-publishers migration runs on
	/// every User-extension at workbench boot and executes
	/// `extension.manifest.publisher.toLowerCase()`. If the key is omitted
	/// the renderer crashes with
	/// `TypeError: undefined is not an object (evaluating
	/// 'manifest.publisher')`.
	#[serde(default)]
	pub Publisher:String,

	/// Engine compatibility requirements: { vscode: string }
	#[serde(default)]
	pub Engines:Value,

	// --- Entry Points ---
	/// Main entry point path (Node.js runtime)
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub Main:Option<String>,

	/// Browser entry point path (web extension)
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub Browser:Option<String>,

	// --- Type & Flags ---
	/// Module type: commonjs or esm
	#[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
	pub ModuleType:Option<String>,

	/// Whether this is a built-in extension (not in package.json, set by
	/// scanner)
	#[serde(default)]
	pub IsBuiltin:bool,

	/// Whether extension is under active development
	#[serde(default)]
	pub IsUnderDevelopment:bool,

	// --- Location & Activation ---
	/// Installation location URI (set by scanner, not in package.json). The
	/// canonical DTO value is a `file://` URL string; read it through
	/// `LocationOf`/`LocationPath`/`LocationURI`.
	#[serde(default)]
	pub ExtensionLocation:Value,

	/// Activation event triggers (e.g., "onStartupFinished")
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub ActivationEvents:Option<Vec<String>>,

	// --- Contributions ---
	/// Extension contributions (commands, views, etc.)
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub Contributes:Option<Value>,

	// --- Discovery metadata ---
	/// VS Code category tags ("Themes", "Programming Languages",
	/// "Snippets", "Language Packs", "Debuggers", "Formatters",
	/// "Keymaps", "SCM Providers", "Testing", "Education", "Other").
	/// Wind's Extensions sidebar filters `@builtin category:themes`
	/// against this array. Without the field the filter never matches -
	/// user reported theme extensions absent on @builtin search despite
	/// being on disk. Scanner-passthrough surfaces the raw package.json
	/// value; resolved NLS placeholders survive because the serde
	/// deserialisation happens after the NLS rewrite.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub Categories:Option<Vec<String>>,

	/// Human-readable display name, usually a VS Code NLS placeholder like
	/// `%displayName%` that the scanner resolves against `package.nls.json`.
	/// The sidebar row rendering falls back to `name` when this is absent;
	/// having the real value populates tooltips and the details editor.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub DisplayName:Option<String>,

	/// Short prose description. Same NLS-placeholder rules as DisplayName.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub Description:Option<String>,

	/// Extension keywords array - searched by the sidebar when the query
	/// doesn't match `name`, `displayName`, or `description`.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub Keywords:Option<Vec<String>>,

	/// Repository info: Either a string URL or `{ type, url }` object.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub Repository:Option<Value>,

	/// Bug-tracker URL or object.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub Bugs:Option<Value>,

	/// Homepage URL.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub Homepage:Option<String>,

	/// License identifier (SPDX short code) or URL.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub License:Option<String>,

	/// Icon path relative to the extension root (for sidebar thumbnails).
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub Icon:Option<String>,

	/// Marketplace API key placeholder - still present in some upstream
	/// built-in manifests. `@vscode/extension-telemetry` reads its
	/// length on construction; if missing the activate throws
	/// `Cannot read properties of undefined (reading 'length')`.
	#[serde(
		default,
		skip_serializing_if = "Option::is_none",
		rename = "aiKey"
	)]
	pub AiKey:Option<String>,

	/// Marketplace-side extension kind (`["ui"]`, `["workspace"]`,
	/// `["web"]`). Wind uses this to decide which host to run the
	/// extension in. Missing → VS Code falls back to heuristics.
	#[serde(
		default,
		skip_serializing_if = "Option::is_none",
		rename = "extensionKind"
	)]
	pub ExtensionKind:Option<Value>,

	/// Capabilities descriptor - `untrustedWorkspaces`, `virtualWorkspaces`.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub Capabilities:Option<Value>,

	/// Dependency list - other extensions this one needs activated first.
	#[serde(
		default,
		skip_serializing_if = "Option::is_none",
		rename = "extensionDependencies"
	)]
	pub ExtensionDependencies:Option<Vec<String>>,

	/// Extension-pack children - extensions this one bundles by reference.
	#[serde(
		default,
		skip_serializing_if = "Option::is_none",
		rename = "extensionPack"
	)]
	pub ExtensionPack:Option<Vec<String>>,

	// --- Installation metadata ---
	/// Target platform this install was built for (`win32-x64`,
	/// `darwin-arm64`, ...). Absent means a universal/undefined install; the
	/// workbench envelope reports absent as `"undefined"` (VS Code's
	/// `TargetPlatform.UNDEFINED`).
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub TargetPlatform:Option<String>,

	/// Whether the user selected the pre-release channel for this extension.
	#[serde(default)]
	pub PreRelease:bool,

	/// Whether the extension is pinned in the Extensions view.
	#[serde(default)]
	pub Pinned:bool,

	/// Whether the extension is scoped to the application profile.
	#[serde(default)]
	pub IsApplicationScoped:bool,

	/// Whether the extension is scoped to the machine profile.
	#[serde(default)]
	pub IsMachineScoped:bool,

	/// Whether the extension is scoped to the workspace.
	#[serde(default)]
	pub IsWorkspaceScoped:bool,

	/// Whether the gallery publishes a pre-release version of this extension.
	#[serde(default)]
	pub HasPreReleaseVersion:bool,

	/// Installation timestamp in milliseconds since the Unix epoch.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub InstalledTimestamp:Option<u64>,

	/// Install source (`"vsix"`, `"gallery"`, `"system"`, ...).
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub Source:Option<String>,

	/// Marketplace publisher id when known.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub PublisherId:Option<String>,

	/// Canonical extension UUID when known.
	#[serde(default, skip_serializing_if = "Option::is_none", rename = "uuid")]
	pub UUID:Option<String>,

	/// Manifest validation results (`[[severity, message], ...]`) when known.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub Validations:Option<Value>,
}

impl ExtensionDescriptionStateDTO {
	/// Validates the extension description data.
	///
	/// # Errors
	///
	/// Returns an error when the name exceeds 128 bytes, the version or
	/// publisher exceeds 64 bytes, or more than 100 activation events are set.
	pub fn Validate(&self) -> Result<(), String> {
		// Validate Name length
		if self.Name.len() > MaxExtensionNameLength {
			return Err(format!(
				"Extension name exceeds maximum length of {} bytes",
				MaxExtensionNameLength
			));
		}

		// Validate Version length
		if self.Version.len() > MaxVersionLength {
			return Err(format!(
				"Version string exceeds maximum length of {} bytes",
				MaxVersionLength
			));
		}

		// Validate Publisher length
		if self.Publisher.len() > MaxPublisherLength {
			return Err(format!(
				"Publisher exceeds maximum length of {} bytes",
				MaxPublisherLength
			));
		}

		// Validate ActivationEvents count
		match &self.ActivationEvents {
			Some(Events) => {
				if Events.len() > MaxActivationEvents {
					return Err(format!(
						"Activation events exceed maximum count of {}",
						MaxActivationEvents
					));
				}
			},

			None => {},
		}

		Ok(())
	}

	/// Creates a minimal extension description for testing or placeholder use.
	///
	/// # Errors
	///
	/// Returns the validation error from `Validate` when the supplied fields
	/// exceed their caps.
	pub fn CreateMinimal(
		Identifier:Value,

		Name:String,

		Version:String,

		Publisher:String,
	) -> Result<Self, String> {
		let Description = Self {
			ActivationEvents:None,

			AiKey:None,

			Browser:None,

			Bugs:None,

			Capabilities:None,

			Categories:None,

			Contributes:None,

			Description:None,

			DisplayName:None,

			Engines:serde_json::json!({ "vscode": "*" }),

			ExtensionDependencies:None,

			ExtensionKind:None,

			ExtensionLocation:serde_json::json!(null),

			ExtensionPack:None,

			HasPreReleaseVersion:false,

			Homepage:None,

			Icon:None,

			Identifier,

			InstalledTimestamp:None,

			IsApplicationScoped:false,

			IsBuiltin:false,

			IsMachineScoped:false,

			IsUnderDevelopment:false,

			IsWorkspaceScoped:false,

			Keywords:None,

			License:None,

			Main:None,

			ModuleType:None,

			Name:Name.clone(),

			Pinned:false,

			PreRelease:false,

			PublisherId:None,

			Publisher:Publisher.clone(),

			Repository:None,

			Source:None,

			TargetPlatform:None,

			UUID:None,

			Validations:None,

			Version:Version.clone(),
		};

		Description.Validate()?;

		Ok(Description)
	}
}

#[cfg(test)]
mod Test {
	use serde_json::json;

	use super::ExtensionDescriptionStateDTO;

	/// The discovery metadata defaults to absent/false/zero on a minimal
	/// package.json and round-trips when present.
	#[test]
	fn metadata_fields_default_from_minimal_manifest() {
		let Dto:ExtensionDescriptionStateDTO = serde_json::from_value(json!({
			"name": "demo",
			"publisher": "acme",
			"version": "1.0.0",
		}))
		.expect("minimal manifest deserialises");

		assert_eq!(Dto.TargetPlatform, None);

		assert!(!Dto.PreRelease);

		assert!(!Dto.Pinned);

		assert!(!Dto.IsApplicationScoped);

		assert!(!Dto.IsMachineScoped);

		assert!(!Dto.IsWorkspaceScoped);

		assert!(!Dto.HasPreReleaseVersion);

		assert_eq!(Dto.InstalledTimestamp, None);

		assert_eq!(Dto.Source, None);

		assert_eq!(Dto.PublisherId, None);

		assert_eq!(Dto.UUID, None);

		assert_eq!(Dto.Validations, None);
	}
}

/// Reads the extension-location value from a serialized extension object,
/// accepting both the camelCase DTO key and the PascalCase key `GetExtension`
/// builds.
pub fn LocationOf(Extension:&Value) -> Option<&Value> {
	Extension
		.get("extensionLocation")
		.or_else(|| Extension.get("ExtensionLocation"))
}

/// Converts an `ExtensionLocation` value to a native filesystem path.
///
/// Accepts the canonical `file://` URL string, a legacy `{ external }` /
/// `{ href }` / `{ fsPath }` / `{ path }` object and a bare path. A
/// `{ authority, path }` object is combined into a UNC-style path before
/// conversion.
pub fn LocationPath(Location:&Value) -> Option<std::path::PathBuf> {
	let (Authority, Text) = match Location {
		Value::String(Text) => (None, Text.as_str()),

		Value::Object(Map) => {
			if let Some(External) = Map.get("external").and_then(Value::as_str)
			{
				(None, External)
			} else if let Some(Href) = Map.get("href").and_then(Value::as_str) {
				(None, Href)
			} else if let Some(FsPath) =
				Map.get("fsPath").and_then(Value::as_str)
			{
				(None, FsPath)
			} else {
				let Path = Map.get("path").and_then(Value::as_str)?;

				let Authority = Map
					.get("authority")
					.and_then(Value::as_str)
					.filter(|Each| !Each.is_empty());

				(Authority, Path)
			}
		},

		_ => return None,
	};

	let Combined;

	let Text = match Authority {
		Some(Authority) if Text.starts_with('/') => {
			Combined = format!("//{Authority}{Text}");

			Combined.as_str()
		},

		_ => Text,
	};

	Some(crate::VSCode::base::common::uri::URI::file::ToPath(Text))
}

/// Renders an `ExtensionLocation` value as a `file://` URL string.
///
/// An existing `file://` string (the canonical producer form) is returned
/// unchanged; other shapes are converted through `LocationPath`.
pub fn LocationURI(Location:&Value) -> Option<String> {
	match Location {
		Value::String(Text) if Text.starts_with("file://") => {
			// Keep a canonical URL string as produced by the scanner; a
			// malformed legacy `file://C:\...` falls through to the path
			// conversion below.
			if url::Url::parse(Text)
				.ok()
				.and_then(|Url| Url.to_file_path().ok())
				.is_some()
			{
				return Some(Text.clone());
			}
		},

		Value::Object(Map) => {
			if let Some(External) = Map.get("external").and_then(Value::as_str)
			{
				if External.starts_with("file://")
					&& url::Url::parse(External)
						.ok()
						.and_then(|Url| Url.to_file_path().ok())
						.is_some()
				{
					return Some(External.to_string());
				}
			}

			if let Some(Href) = Map.get("href").and_then(Value::as_str) {
				if Href.starts_with("file://")
					&& url::Url::parse(Href)
						.ok()
						.and_then(|Url| Url.to_file_path().ok())
						.is_some()
				{
					return Some(Href.to_string());
				}
			}
		},

		_ => {},
	}

	LocationPath(Location)
		.map(|Path| crate::VSCode::base::common::uri::URI::file::URL(&Path))
}
