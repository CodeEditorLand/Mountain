//! # LibraryMountain::Environment::FileSystemProvider::Registry: extension file-system provider registry
//!
//! ## Contract
//!
//! - `Register(<Scheme>, <Handle>, <Capabilities>, <ReadOnlyMessage>,
//!   <SideCarIdentifier>) -> Result<Registration, String>`: records the
//!   scheme → provider handle/capabilities entry in a process-global map,
//!   replacing any previous entry for the same scheme or handle.
//! - `RegisterWithExtension(<Scheme>, <Handle>, <Capabilities>,
//!   <ReadOnlyMessage>, <SideCarIdentifier>, <ExtensionIdentifier>)`: same as
//!   `Register` while also recording the contributing extension id when the
//!   caller has one (the ext host's positional registration has none).
//! - `UnregisterByHandle(<Handle>) -> Option<Registration>` and
//!   `UnregisterByScheme(<Scheme>) -> Option<Registration>`: remove the entry
//!   and its reverse handle mapping.
//! - `Lookup(<Scheme>) -> Option<Registration>`: returns the registration for
//!   a URI scheme.
//! - `Clear()`: removes every registration; called by the Cocoon lifecycle
//!   (`LaunchAndManageCocoonSideCar` before spawning a fresh host and
//!   `HardKillCocoon` when the host is killed) and by tests.
//! - `SchemeOf(<Text>) -> Option<String>`: extracts a non-`file` URI scheme
//!   from a path or URI string; returns `None` for bare paths, Windows drive
//!   paths (`C:\...`), and `file:` URIs.
//! - `Components(<Text>) -> Value` and `ResourceFrom(<Raw>, <FallbackText>) ->
//!   Value`: build the `{scheme, authority, path, query, fragment}` URI
//!   component object sent to `ExtHostFileSystem`; a raw URI object in the
//!   request parameters wins over parsing the text.
//! - `NumberAt(<Params>, <Key>, <Index>) -> Option<u64>`: reads a handle or
//!   capability count from an object field or positional argument, accepting
//!   a number, a numeric string, or a `{ "value": ... }` wrapper.
//! - `RegisterFromParams(<Params>) -> Result<Registration, String>` and
//!   `UnregisterFromParams(<Params>) -> Option<Registration>`: convenience
//!   adapters for the legacy `register_file_system_provider` /
//!   `unregister_file_system_provider` notification payloads
//!   (`{scheme, handle, capabilities, readOnlyMessage, sidecar}`).
//! - `MUST` normalize schemes to lowercase so URI scheme comparisons are
//!   stable (mechanism: `to_ascii_lowercase`).
//! - Refuses an empty or invalid scheme, the reserved `file` scheme, and a
//!   missing handle with `Err(String)`.
//!
//! ## Limits
//!
//! - The registry is in-memory and process-global: it is not persisted to
//!   `ApplicationState` or disk. It is cleared on every Cocoon launch (restart
//!   or reload) and on hard kill, so a new extension host starts empty until
//!   the next `registerFileSystemProvider` arrives.
//! - Capability bits are stored but only `Readonly`, `FileFolderCopy` and
//!   `PathCaseSensitive` are consulted by the bridge; the remaining VS Code
//!   flags (`Trash`, `FileOpenReadWriteClose`, atomic flags) are passed through
//!   as recorded but not enforced.
//! - A registration is keyed by scheme, not by authority: two providers for
//!   the same scheme (one per remote authority) cannot coexist.
//! - A raw URI object's `path`/`query`/`fragment` are forwarded verbatim
//!   (VS Code `URIComponents` are already decoded); only string URIs are
//!   parsed and percent-decoded.
//! - A relative local path containing a colon (`foo:bar`) is treated as a URI
//!   with scheme `foo`; absolute paths and Windows drive paths are not.
//!
//! Because: the generic-request handlers that forward `workspace.fs` calls do
//! not receive a `MountainEnvironment`, so the scheme table is shared process
//! state rather than a field of the environment.

use std::collections::HashMap;

use once_cell::sync::Lazy;
use parking_lot::RwLock;
use serde_json::{Value, json};

use crate::dev_log;

/// `FileSystemProviderCapabilities.FileReadWrite` (bit 1): the provider serves
/// ordinary whole-file reads and writes.
pub const CapabilityFileReadWrite:u64 = 2;

/// `FileSystemProviderCapabilities.FileFolderCopy`: the provider implements
/// `copy`.
pub const CapabilityFileFolderCopy:u64 = 8;

/// `FileSystemProviderCapabilities.PathCaseSensitive`: the provider compares
/// paths case-sensitively.
pub const CapabilityPathCaseSensitive:u64 = 1024;

/// `FileSystemProviderCapabilities.Readonly`: writes, creates, deletes and
/// renames are refused by the provider.
pub const CapabilityReadonly:u64 = 2048;

/// `FileSystemProviderCapabilities.Trash`: the provider supports `useTrash`.
pub const CapabilityTrash:u64 = 4096;

/// The sidecar that hosts the vanilla extension host by default.
pub const DefaultSideCarIdentifier:&str = "cocoon-main";

/// One registered extension file-system provider.
#[derive(Clone, Debug)]
pub struct Registration {
	/// URI scheme served by this provider (normalized lowercase).
	pub Scheme:String,

	/// Extension-host provider handle passed to `ExtHostFileSystem.$*`.
	pub Handle:u64,

	/// Sidecar hosting the extension host that owns `Handle`.
	pub SideCarIdentifier:String,

	/// VS Code `FileSystemProviderCapabilities` bitmask.
	pub Capabilities:u64,

	/// `true` when `CapabilityReadonly` is set.
	pub ReadOnly:bool,

	/// `true` when `CapabilityPathCaseSensitive` is set.
	pub CaseSensitive:bool,

	/// Optional `IMarkdownString` explaining why the provider is read-only.
	pub ReadOnlyMessage:Option<Value>,

	/// Optional contributing extension identifier (from an object payload's
	/// `extensionId` / `extension_id`, when present).
	pub ExtensionIdentifier:Option<Value>,
}

impl Registration {
	/// Whether every bit of `Flag` is set in `Capabilities`.
	pub fn HasCapability(&self, Flag:u64) -> bool {
		self.Capabilities & Flag == Flag
	}
}

/// Registry state keyed in both directions so unregister-by-handle works.
#[derive(Default)]
struct State {
	ByScheme:HashMap<String, Registration>,

	ByHandle:HashMap<u64, String>,
}

/// Process-global scheme/handle table.
static Registry:Lazy<RwLock<State>> =
	Lazy::new(|| RwLock::new(State::default()));

/// Returns the lowercased scheme when `Text` is a URI with a valid non-`file`
/// scheme; `None` for a bare path or a `file:` URI.
pub fn SchemeOf(Text:&str) -> Option<String> {
	let Trimmed = Text.trim();

	if Trimmed.is_empty() {
		return None;
	}

	let Colon = Trimmed.find(':')?;

	if Colon == 0 {
		return None;
	}

	let Scheme = &Trimmed[..Colon];

	let mut Characters = Scheme.chars();

	let First = Characters.next()?;

	if !First.is_ascii_alphabetic() {
		return None;
	}

	if !Characters.all(|Character| {
		Character.is_ascii_alphanumeric()
			|| matches!(Character, '+' | '-' | '.')
	}) {
		return None;
	}

	// A single letter followed by ':' is a Windows drive (`C:\...`), not a
	// URI scheme.
	if Scheme.len() == 1 {
		return None;
	}

	let Normalized = Scheme.to_ascii_lowercase();

	if Normalized == "file" {
		return None;
	}

	Some(Normalized)
}

/// Returns whether `Scheme` has valid URI-scheme syntax.
fn ValidScheme(Scheme:&str) -> bool {
	let mut Characters = Scheme.chars();

	let Some(First) = Characters.next() else {
		return false;
	};

	if !First.is_ascii_alphabetic() {
		return false;
	}

	Characters.all(|Character| {
		Character.is_ascii_alphanumeric()
			|| matches!(Character, '+' | '-' | '.')
	})
}

/// The human-readable reason returned for a scheme with no provider.
pub fn UnsupportedSchemeMessage(Scheme:&str) -> String {
	format!("No file system provider registered for scheme '{}'", Scheme)
}

/// Registers or replaces a provider for `Scheme`.
///
/// # Errors
///
/// Returns `Err` when `Scheme` is empty/invalid or is the reserved `file`
/// scheme.
pub fn Register(
	Scheme:&str,

	Handle:u64,

	Capabilities:u64,

	ReadOnlyMessage:Option<Value>,

	SideCarIdentifier:&str,
) -> Result<Registration,String> {
	RegisterWithExtension(
		Scheme,
		Handle,
		Capabilities,
		ReadOnlyMessage,
		SideCarIdentifier,
		None,
	)
}

/// Registers or replaces a provider for `Scheme`, recording the contributing
/// extension identifier when known.
///
/// # Errors
///
/// Returns `Err` when `Scheme` is empty/invalid or is the reserved `file`
/// scheme.
pub fn RegisterWithExtension(
	Scheme:&str,

	Handle:u64,

	Capabilities:u64,

	ReadOnlyMessage:Option<Value>,

	SideCarIdentifier:&str,

	ExtensionIdentifier:Option<Value>,
) -> Result<Registration,String> {
	let Normalized = Scheme.trim().to_ascii_lowercase();

	if Normalized.is_empty() {
		return Err("registerFileSystemProvider: scheme is required".to_string());
	}

	if !ValidScheme(&Normalized) {
		return Err(format!(
			"registerFileSystemProvider: invalid scheme '{}'",
			Scheme
		));
	}

	if Normalized == "file" {
		return Err(
			"registerFileSystemProvider: the 'file' scheme is reserved for \
			 the host file system"
				.to_string(),
		);
	}

	let SideCar = match SideCarIdentifier.trim().is_empty() {
		true => DefaultSideCarIdentifier.to_string(),

		false => SideCarIdentifier.trim().to_string(),
	};

	let Entry = Registration {
		Capabilities,

		CaseSensitive:Capabilities & CapabilityPathCaseSensitive
			== CapabilityPathCaseSensitive,

		ExtensionIdentifier,

		Handle,

		ReadOnly:Capabilities & CapabilityReadonly == CapabilityReadonly,

		ReadOnlyMessage,

		Scheme:Normalized.clone(),

		SideCarIdentifier:SideCar,
	};

	{
		let mut Guard = Registry.write();

		// Drop a stale handle mapping from a previous registration of this
		// scheme.
		let PreviousHandle =
			Guard.ByScheme.get(&Normalized).map(|Previous| Previous.Handle);

		if let Some(PreviousHandle) = PreviousHandle {
			if PreviousHandle != Handle {
				Guard.ByHandle.remove(&PreviousHandle);
			}
		}

		// A handle can only name one scheme; re-registering it moves it.
		if let Some(PreviousScheme) = Guard.ByHandle.get(&Handle).cloned() {
			if PreviousScheme != Normalized {
				Guard.ByScheme.remove(&PreviousScheme);
			}
		}

		Guard.ByHandle.insert(Handle, Normalized.clone());

		Guard.ByScheme.insert(Normalized, Entry.clone());
	}

	dev_log!(
		"provider-register",
		"[FileSystemProvider] registered scheme='{}' handle={} capabilities={}",
		Entry.Scheme,
		Entry.Handle,
		Entry.Capabilities
	);

	Ok(Entry)
}

/// Removes the provider registered under `Handle`.
pub fn UnregisterByHandle(Handle:u64) -> Option<Registration> {
	let Removed = {
		let mut Guard = Registry.write();

		match Guard.ByHandle.remove(&Handle) {
			Some(Scheme) => Guard.ByScheme.remove(&Scheme),

			None => None,
		}
	};

	if let Some(Registration) = &Removed {
		dev_log!(
			"provider-register",
			"[FileSystemProvider] unregistered scheme='{}' handle={}",
			Registration.Scheme,
			Handle
		);
	}

	Removed
}

/// Removes the provider registered for `Scheme`.
pub fn UnregisterByScheme(Scheme:&str) -> Option<Registration> {
	let Normalized = Scheme.trim().to_ascii_lowercase();

	let Removed = {
		let mut Guard = Registry.write();

		match Guard.ByScheme.remove(&Normalized) {
			Some(Registration) => {
				Guard.ByHandle.remove(&Registration.Handle);

				Some(Registration)
			},

			None => None,
		}
	};

	if let Some(Registration) = &Removed {
		dev_log!(
			"provider-register",
			"[FileSystemProvider] unregistered scheme='{}' handle={}",
			Registration.Scheme,
			Registration.Handle
		);
	}

	Removed
}

/// Returns the registration for `Scheme`, if any.
pub fn Lookup(Scheme:&str) -> Option<Registration> {
	let Normalized = Scheme.trim().to_ascii_lowercase();

	Registry.read().ByScheme.get(&Normalized).cloned()
}

/// Returns a snapshot of every registered provider.
pub fn Snapshot() -> Vec<Registration> {
	Registry.read().ByScheme.values().cloned().collect()
}

/// Removes every registration.
pub fn Clear() {
	let mut Guard = Registry.write();

	Guard.ByScheme.clear();

	Guard.ByHandle.clear();
}

/// Extracts a numeric field from an object or positional parameter.
pub fn NumberAt(Params:&Value, Key:&str, Index:usize) -> Option<u64> {
	let Raw = match Params {
		Value::Object(Map) => Map.get(Key),

		Value::Array(Items) => Items.get(Index),

		_ => None,
	}?;

	NumberValue(Raw)
}

/// Reads a string field from an object parameter, unwrapping `{ "value": ... }`.
fn TextField(Params:&Value, Key:&str) -> Option<String> {
	let Value::Object(Map) = Params else {
		return None;
	};

	match Map.get(Key)? {
		Value::String(Text) => Some(Text.clone()),

		Value::Object(Inner) => {
			Inner.get("value").and_then(Value::as_str).map(str::to_string)
		},

		_ => None,
	}
}

/// Registers a provider from a legacy notification payload object.
///
/// # Errors
///
/// Returns `Err` when the payload lacks a valid `handle`/`scheme` or the
/// registry rejects the scheme.
pub fn RegisterFromParams(Params:&Value) -> Result<Registration, String> {
	let Scheme = TextField(Params, "scheme")
		.or_else(|| TextField(Params, "Scheme"))
		.unwrap_or_default();

	let Handle = NumberAt(Params, "handle", 0).ok_or_else(|| {
		"register_file_system_provider: missing or invalid 'handle'"
			.to_string()
	})?;

	let mut Capabilities = NumberAt(Params, "capabilities", 1)
		.unwrap_or(CapabilityFileReadWrite);

	if Params
		.get("isReadonly")
		.and_then(Value::as_bool)
		.unwrap_or(false)
	{
		Capabilities |= CapabilityReadonly;
	}

	if Params
		.get("isCaseSensitive")
		.and_then(Value::as_bool)
		.unwrap_or(false)
	{
		Capabilities |= CapabilityPathCaseSensitive;
	}

	let ReadOnlyMessage = Params
		.get("readOnlyMessage")
		.or_else(|| Params.get("readonlyMessage"))
		.cloned();

	let SideCar = TextField(Params, "sidecar")
		.or_else(|| TextField(Params, "sidecarId"))
		.unwrap_or_else(|| DefaultSideCarIdentifier.to_string());

	let ExtensionIdentifier = Params
		.get("extensionId")
		.or_else(|| Params.get("extension_id"))
		.cloned();

	RegisterWithExtension(
		&Scheme,
		Handle,
		Capabilities,
		ReadOnlyMessage,
		&SideCar,
		ExtensionIdentifier,
	)
}

/// Removes a provider from a legacy notification payload object, by `handle`
/// when present or by `scheme` otherwise.
pub fn UnregisterFromParams(Params:&Value) -> Option<Registration> {
	if let Some(Handle) = NumberAt(Params, "handle", 0) {
		return UnregisterByHandle(Handle);
	}

	match TextField(Params, "scheme") {
		Some(Scheme) if !Scheme.trim().is_empty() => {
			UnregisterByScheme(&Scheme)
		},

		_ => None,
	}
}

/// Reads a number, numeric string, or `{ "value": ... }` wrapper as `u64`.
fn NumberValue(Raw:&Value) -> Option<u64> {
	match Raw {
		Value::Number(Number) => Number.as_u64(),

		Value::String(Text) => Text.trim().parse::<u64>().ok(),

		Value::Object(Map) => {
			Map.get("value").and_then(NumberValue)
		},

		_ => None,
	}
}

/// Builds URI components from an already-parsed JSON object.
fn ComponentsFromObject(Map:&serde_json::Map<String, Value>) -> Value {
	let Field = |Key:&str| -> String {
		Map.get(Key)
			.and_then(Value::as_str)
			.unwrap_or("")
			.to_string()
	};

	json!({
		"authority": Field("authority"),
		"fragment": Field("fragment"),
		"path": Field("path"),
		"query": Field("query"),
		"scheme": Field("scheme").to_ascii_lowercase(),
	})
}

/// Builds URI components from a URI string; a string without a parseable
/// scheme yields an empty-scheme object.
pub fn Components(Text:&str) -> Value {
	let Trimmed = Text.trim();

	match url::Url::parse(Trimmed) {
		Ok(Parsed) => {
			let mut Authority = String::new();

			if !Parsed.username().is_empty() {
				Authority.push_str(Parsed.username());

				if let Some(Password) = Parsed.password() {
					Authority.push(':');

					Authority.push_str(Password);
				}

				Authority.push('@');
			}

			Authority.push_str(Parsed.host_str().unwrap_or(""));

			if let Some(Port) = Parsed.port() {
				Authority.push(':');

				Authority.push_str(&Port.to_string());
			}

			json!({
				"authority": Authority,
				"fragment": crate::Environment::Utility::PercentDecode::Fn(
					Parsed.fragment().unwrap_or("")
				),
				"path": crate::Environment::Utility::PercentDecode::Fn(
					Parsed.path()
				),
				"query": crate::Environment::Utility::PercentDecode::Fn(
					Parsed.query().unwrap_or("")
				),
				"scheme": Parsed.scheme(),
			})
		},

		Err(_) => {
			// Fallback: split `scheme:rest` manually so an unusual scheme that
			// `url` refuses still reaches the ext host with its components.
			match Trimmed.split_once(':') {
				Some((Scheme, Rest)) => {
					let (Authority, Path) = match Rest.strip_prefix("//") {
						Some(AfterAuthority) => {
							match AfterAuthority.split_once('/') {
								Some((Host, Tail)) => {
									(Host.to_string(), format!("/{Tail}"))
								},

								None => {
									(AfterAuthority.to_string(), String::new())
								},
							}
						},

						None => (String::new(), Rest.to_string()),
					};

					json!({
						"authority": Authority,
						"fragment": "",
						"path": Path,
						"query": "",
						"scheme": Scheme.to_ascii_lowercase(),
					})
				},

				None => json!({
					"authority": "",
					"fragment": "",
					"path": Trimmed,
					"query": "",
					"scheme": "",
				}),
			}
		},
	}
}

/// Recursively finds the first URI-component object in `Raw`.
fn FindUriObject(Raw:&Value) -> Option<Value> {
	match Raw {
		Value::Object(Map) => {
			if Map.get("scheme").and_then(Value::as_str).is_some() {
				return Some(ComponentsFromObject(Map));
			}

			for Key in [
				"uri",
				"path",
				"resource",
				"source",
				"target",
				"from",
				"to",
				"oldUri",
				"newUri",
			] {
				if let Some(Inner) = Map.get(Key) {
					if let Some(Found) = FindUriObject(Inner) {
						return Some(Found);
					}
				}
			}

			None
		},

		Value::Array(Items) => Items.iter().find_map(FindUriObject),

		_ => None,
	}
}

/// Builds URI components for a request argument, preferring a raw URI object
/// in `Raw` and falling back to parsing `FallbackText`.
pub fn ResourceFrom(Raw:Option<&Value>, FallbackText:&str) -> Value {
	if let Some(RawValue) = Raw {
		if let Some(Found) = FindUriObject(RawValue) {
			return Found;
		}
	}

	Components(FallbackText)
}
