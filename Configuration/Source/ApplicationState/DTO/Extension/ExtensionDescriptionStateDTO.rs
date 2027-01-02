//! # LibraryMountain::ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO: extension manifest state
//!
//! ## Contract
//!
//! - `Validate() -> Result<(), String>`: checks name, version, publisher and
//!   activation-event limits.
//! - `CreateMinimal(<Identifier>, <Name>, <Version>, <Publisher>) ->
//!   Result<ExtensionDescriptionStateDTO, String>`: builds a placeholder with
//!   `Engines` `{ "vscode": "*" }` and validates it.
//! - `ProjectManifest(<Hosted::ExtensionManifest::Manifest::Struct>) -> Self`:
//!   builds a description from the one shared manifest snapshot on neutral
//!   discovery defaults; live scanning and cache hydration both project through
//!   it instead of deserialising a raw `package.json` value.
//! - `MUST` deserialise camelCase package.json fields into PascalCase Rust
//!   fields, defaulting missing `Identifier`, `ExtensionLocation` and
//!   `IsBuiltin` to zero values.
//! - `MUST` serialise `Name`, `Version` and `Publisher` even when empty because
//!   the renderer reads them unconditionally.
//! - `MUST` carry the manifest's `enabledApiProposals` array on every
//!   description and serialise it as an array even when the manifest declares
//!   none: the extension host's proposed-API gate reads `enabledApiProposals`
//!   on each `extensions.allExtensions` entry, and a missing key makes
//!   built-ins such as `vscode.git` fail activation with `CANNOT use API
//!   proposal`.
//! - Discovery and installation metadata (`TargetPlatform`, `PreRelease`,
//!   `Pinned`, `IsApplicationScoped`, `IsMachineScoped`, `IsWorkspaceScoped`,
//!   `HasPreReleaseVersion`, `InstalledTimestamp`, `Source`, `PublisherID`,
//!   `UUID`, `Validations`) is carried on the same DTO so the scanner,
//!   installer and `extensions:getInstalled` envelope share one persisted
//!   record instead of synthesising defaults. `TargetPlatform` is `None` for a
//!   universal install and `Some("win32-x64")`-style for a platform build.
//! - `Preview` (`preview`) and `API` (`api`) carry the two remaining
//!   `IExtensionDescription` manifest fields the Cocoon normalizer reads; both
//!   are optional and omitted when absent so historic manifests keep their wire
//!   shape.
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

/// The deserialised content of an extension's `package.json`, augmented with
/// location information and discovery metadata.
///
/// Stored in `ApplicationState` to provide the extension host with the list of
/// available extensions and their capabilities. VS Code extensions use
/// camelCase in package.json; serde renames from PascalCase Rust fields to
/// camelCase JSON automatically. Fields absent from package.json (`Identifier`,
/// `ExtensionLocation`, `IsBuiltin`) default to their zero values.
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct ExtensionExtensionDescriptionStateDTO {
	// --- Core Metadata ---
	/// Extension identifier: { value: string, uuid?: string }
	/// Not present in package.json - constructed from publisher.name after
	/// parsing.
	#[serde(default)]
	pub Identifier: Value,

	/// Extension name (from package.json "name")
	/// Always serialized, even when empty, because VS Code's scanner and
	/// the trusted-publishers migration (`extensions.contribution.ts`) both
	/// evaluate `extension.manifest.name.toLowerCase()` unconditionally.
	/// Dropping the field would leave a bare `undefined` and crash the
	/// renderer with `TypeError: undefined is not an object`.
	#[serde(default)]
	pub Name: String,

	/// Semantic version string (e.g., "1.0.0").
	/// Always serialized for the same reason as `Name` / `Publisher`: the
	/// renderer reads `manifest.version` in several hot paths and crashes
	/// if the field is missing outright.
	#[serde(default)]
	pub Version: String,

	/// Publisher name or identifier.
	/// Always serialized, even when empty. VS Code's
	/// `extensions.contribution.ts` trusted-publishers migration runs on
	/// every User-extension at workbench boot and executes
	/// `extension.manifest.publisher.toLowerCase()`. If the key is omitted
	/// the renderer crashes with
	/// `TypeError: undefined is not an object (evaluating
	/// 'manifest.publisher')`.
	#[serde(default)]
	pub Publisher: String,

	/// Engine compatibility requirements: { vscode: string }
	#[serde(default)]
	pub Engines: Value,

	/// API proposals the extension may use, copied verbatim from package.json
	/// `enabledApiProposals`. Cocoon's extension host checks
	/// `extension.enabledApiProposals.includes(proposal)` in
	/// `checkProposedApiEnabled`; omitting the key made `vscode.git`,
	/// `vscode.configuration-editing` and `vscode.json-language-features`
	/// reach the host with no proposals and fail activation. Always serialised
	/// (empty array when the manifest declares none) so every description has
	/// the stable `string[]` shape the host expects.
	#[serde(
		default,
		rename = "enabledApiProposals",
		alias = "enabledAPIProposals"
	)]
	pub EnabledAPIProposals: Vec<String>,

	// --- Entry Points ---
	/// Main entry point path (Node.js runtime)
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub Main: Option<String>,

	/// Browser entry point path (web extension)
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub Browser: Option<String>,

	// --- Type & Flags ---
	/// Module type: commonjs or esm
	#[serde(
		rename = "type",
		alias = "moduleType",
		default,
		skip_serializing_if = "Option::is_none"
	)]
	pub ModuleType: Option<String>,

	/// Whether this is a built-in extension (not in package.json, set by
	/// scanner)
	#[serde(default)]
	pub IsBuiltin: bool,

	/// Whether extension is under active development
	#[serde(default)]
	pub IsUnderDevelopment: bool,

	// --- Location & Activation ---
	/// Installation location URI (set by scanner, not in package.json). The
	/// canonical DTO value is a `file://` URL string; read it through
	/// `LocationOf`/`LocationPath`/`LocationURI`.
	#[serde(default)]
	pub ExtensionLocation: Value,

	/// Activation event triggers (e.g., "onStartupFinished")
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub ActivationEvents: Option<Vec<String>>,

	// --- Contributions ---
	/// Extension contributions (commands, views, etc.)
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub Contributes: Option<Value>,

	/// Normalized activation and contribution rows derived once by
	/// `Hosted::ExtensionManifest` (`Land.ExtensionManifest/1`): the
	/// normalized activation events plus typed commands, menus, keybindings,
	/// configuration schema, views, languages, grammars, themes and section
	/// counts. Cocoon's InitData consumes this row instead of deriving
	/// activation events from raw `contributes`.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub ContributionRows: Option<Value>,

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
	pub Categories: Option<Vec<String>>,

	/// Human-readable display name, usually a VS Code NLS placeholder like
	/// `%displayName%` that the scanner resolves against `package.nls.json`.
	/// The sidebar row rendering falls back to `name` when this is absent;
	/// having the real value populates tooltips and the details editor.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub DisplayName: Option<String>,

	/// Short prose description. Same NLS-placeholder rules as DisplayName.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub Description: Option<String>,

	/// Extension keywords array - searched by the sidebar when the query
	/// doesn't match `name`, `displayName`, or `description`.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub Keywords: Option<Vec<String>>,

	/// Repository info: Either a string URL or `{ type, url }` object.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub Repository: Option<Value>,

	/// Bug-tracker URL or object.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub Bugs: Option<Value>,

	/// Homepage URL.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub Homepage: Option<String>,

	/// License identifier (SPDX short code) or URL.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub License: Option<String>,

	/// Icon path relative to the extension root (for sidebar thumbnails).
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub Icon: Option<String>,

	/// Marketplace API key placeholder - still present in some upstream
	/// built-in manifests. `@vscode/extension-telemetry` reads its
	/// length on construction; if missing the activate throws
	/// `Cannot read properties of undefined (reading 'length')`.
	#[serde(
		default,
		skip_serializing_if = "Option::is_none",
		rename = "aiKey"
	)]
	pub AIKey: Option<String>,

	/// Marketplace-side extension kind (`["ui"]`, `["workspace"]`,
	/// `["web"]`). Wind uses this to decide which host to run the
	/// extension in. Missing → VS Code falls back to heuristics.
	#[serde(
		default,
		skip_serializing_if = "Option::is_none",
		rename = "extensionKind"
	)]
	pub ExtensionKind: Option<Value>,

	/// Capabilities descriptor - `untrustedWorkspaces`, `virtualWorkspaces`.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub Capabilities: Option<Value>,

	/// Dependency list - other extensions this one needs activated first.
	#[serde(
		default,
		skip_serializing_if = "Option::is_none",
		rename = "extensionDependencies"
	)]
	pub ExtensionDependencies: Option<Vec<String>>,

	/// Extension-pack children - extensions this one bundles by reference.
	#[serde(
		default,
		skip_serializing_if = "Option::is_none",
		rename = "extensionPack"
	)]
	pub ExtensionPack: Option<Vec<String>>,

	// --- Installation metadata ---
	/// Target platform this install was built for (`win32-x64`,
	/// `darwin-arm64`, ...). Absent means a universal/undefined install; the
	/// workbench envelope reports absent as `"undefined"` (VS Code's
	/// `TargetPlatform.UNDEFINED`).
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub TargetPlatform: Option<String>,

	/// Whether the user selected the pre-release channel for this extension.
	#[serde(default)]
	pub PreRelease: bool,

	/// Whether the extension is pinned in the Extensions view.
	#[serde(default)]
	pub Pinned: bool,

	/// Whether the extension is scoped to the application profile.
	#[serde(default)]
	pub IsApplicationScoped: bool,

	/// Whether the extension is scoped to the machine profile.
	#[serde(default)]
	pub IsMachineScoped: bool,

	/// Whether the extension is scoped to the workspace.
	#[serde(default)]
	pub IsWorkspaceScoped: bool,

	/// Whether the gallery publishes a pre-release version of this extension.
	#[serde(default)]
	pub HasPreReleaseVersion: bool,

	/// Installation timestamp in milliseconds since the Unix epoch.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub InstalledTimestamp: Option<u64>,

	/// Install source (`"vsix"`, `"gallery"`, `"system"`, ...).
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub Source: Option<String>,

	/// Marketplace publisher id when known.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	#[serde(rename = "publisherId", alias = "publisherID")]
	pub PublisherID: Option<String>,

	/// Canonical extension UUID when known.
	#[serde(
		default,
		skip_serializing_if = "Option::is_none",
		rename = "uuid",
		alias = "uUID"
	)]
	pub UUID: Option<String>,

	/// Manifest validation results (`[[severity, message], ...]`) when known.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub Validations: Option<Value>,

	/// Whether this extension is a preview version (`preview` in
	/// `package.json`).
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub Preview: Option<bool>,

	/// API version declared by the extension manifest (`api` in
	/// `package.json`).
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub API: Option<String>,
}

mod Support;
pub mod ApplyManifest;
pub mod ProjectManifest;
pub mod LocationOf;
pub mod LocationPath;
pub mod LocationURI;
pub mod Validate;
pub mod CreateMinimal;

#[cfg(test)]
mod Test;

use serde::{Deserialize, Serialize};
use serde_json::Value;
