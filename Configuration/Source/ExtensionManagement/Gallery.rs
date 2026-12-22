//! # LibraryMountain::ExtensionManagement::Gallery: Open VSX gallery client
//!
//! ## Contract
//!
//! - `Search(<Query>, <Offset>, <Size>) -> Result<Value, String>`: queries the
//!   Open VSX search endpoint and returns `{galleryExtensions, total}`; a blank
//!   query returns an empty result without a request.
//! - `Query(<IDs>) -> Result<Vec<Value>, String>`: fetches one registry entry
//!   per `publisher.name` identifier, skipping unknown or malformed ids.
//! - `Download(<Identifier>, <Version>) -> Result<Value, String>`: fetches
//!   metadata and whole VSIX bytes, writes them under
//!   `<FiddeeRoot>/cache/extensions/` and returns a `file://` URI component.
//! - `ControlManifest() -> Value`: returns the empty control-manifest shape.
//! - `Now_Seconds() -> u64`: seconds since the Unix epoch, `0` on error.
//! - Refuses an empty query or id with an empty result (mechanism: trim/empty
//!   checks), and registry, parse, missing-asset or write failures with
//!   `Err(String)` naming the step (mechanism: `Result`/`map_err`).
//!
//! ## Limits
//!
//! - `Query` skips per-id non-success responses or unreadable bodies rather
//!   than returning an error.
//! - `Search` drops entries missing `namespace` or `name`.
//! - `Download` does not verify VSIX contents or checksum, and writes nothing
//!   only because the whole body is fetched before the write.
//!
//! Because: the workbench gallery manifest names Open VSX and one client owns
//! the registry URL and extension shape.

use std::{
	path::PathBuf,
	sync::OnceLock,
	time::{SystemTime, UNIX_EPOCH},
};

use serde_json::{Value, json};

/// The one HTTP client: one connection pool across gallery calls.
fn Client() -> Result<&'static reqwest::Client, String> {

	static Shared:OnceLock<reqwest::Client> = OnceLock::new();

	if let Some(Ready) = Shared.get() {
		return Ok(Ready);
	}

	let _ = Shared.set(
		reqwest::Client::builder()
			.user_agent(format!("Land/{}", env!("CARGO_PKG_VERSION")))
			.build()
			.map_err(|Error| {
				format!("gallery: client build failed: {Error}")
			})?,
	);

	Shared
		.get()
		.ok_or_else(|| String::from("gallery: client unavailable after build"))
}

/// Milliseconds since the Unix epoch for a registry ISO-8601 timestamp, or
/// `0` when the field is absent or unparseable.
fn Timestamp_Ms(Value:&Value) -> u64 {

	let Text = match Value.as_str() {
		Some(Text) => Text,

		None => {
			return 0;
		},
	};

	match chrono::DateTime::parse_from_rfc3339(Text) {
		Ok(Parsed) => {
			let Millis = Parsed.timestamp_millis();

			match Millis < 0 {
				true => 0,

				false => Millis as u64,
			}
		},

		Err(_) => 0,
	}
}

/// One registry extension mapped to the gallery extension shape the workbench
/// revives (`identifier`, `publisher`, `versions`, display metadata).
fn To_Extension(Entry:&Value) -> Option<Value> {

	let Namespace = Entry.get("namespace")?.as_str()?;

	let Name = Entry.get("name")?.as_str()?;

	let Version = Entry.get("version").and_then(Value::as_str).unwrap_or("");

	let Download = Entry
		.get("files")
		.and_then(|Files| Files.get("download"))
		.and_then(Value::as_str)
		.unwrap_or("");

	let Icon = Entry
		.get("files")
		.and_then(|Files| Files.get("icon"))
		.and_then(Value::as_str)
		.unwrap_or("");

	let Display =
		Entry.get("displayName").and_then(Value::as_str).unwrap_or(Name);

	let Description =
		Entry.get("description").and_then(Value::as_str).unwrap_or("");

	let Target = Entry
		.get("targetPlatform")
		.and_then(Value::as_str)
		.unwrap_or("universal");

	let Categories = Entry
		.get("categories")
		.and_then(Value::as_array)
		.cloned()
		.unwrap_or_default();

	let Tags = Entry
		.get("tags")
		.and_then(Value::as_array)
		.cloned()
		.unwrap_or_default();

	let Updated = Timestamp_Ms(Entry.get("timestamp").unwrap_or(&Value::Null));

	Some(json!({
		"categories": Categories,
		"description": Description,
		"displayName": Display,
		"iconUrl": Icon,
		"identifier": { "id": format!("{Namespace}.{Name}") },
		"installCount": Entry.get("downloadCount").and_then(Value::as_u64).unwrap_or(0),
		"lastUpdated": Updated,
		"name": Name,
		"publishedDate": Updated,
		"publisher": {
			"displayName": Namespace,
			"publisherName": Namespace,
		},
		"publisherDisplayName": Namespace,
		"rating": Entry.get("averageRating").and_then(Value::as_f64).unwrap_or(0.0),
		"shortDescription": Description,
		"state": 0,
		"tags": Tags,
		"versions": [{
			"assetUri": Download,
			"fallbackAssetUri": Download,
			"files": [{ "assetType": "Microsoft.VisualStudio.Services.VSIXPackage", "source": Download }],
			"properties": [],
			"targetPlatform": Target,
			"version": Version,
		}],
	}))
}

/// Free-text gallery search: `{ galleryExtensions, total }`.
///
/// An empty query answers an empty result rather than asking the registry
/// for everything.
///
/// # Errors
///
/// Returns an error string when the client cannot be built, the request fails,
/// the status is not successful, or the body is unreadable.
pub async fn Search(Query:&str, Offset:u64, Size:u64) -> Result<Value, String> {

	if Query.trim().is_empty() {
		return Ok(json!({ "galleryExtensions": [], "total": 0 }));
	}

	let mut Endpoint = url::Url::parse(&format!(
		"{}/-/search",

		Common::Probe::Gallery::Service
	))
	.map_err(|Error| format!("gallery: invalid search URL: {Error}"))?;

	Endpoint
		.query_pairs_mut()
		.append_pair("query", Query)
		.append_pair("offset", &Offset.to_string())
		.append_pair("size", &Size.to_string())
		.append_pair("includeAllVersions", "true");

	let Response =
		Client()?.get(Endpoint).send().await.map_err(|Error| {
			format!("gallery: search request failed: {Error}")
		})?;

	if !Response.status().is_success() {
		return Err(format!("gallery: search answered {}", Response.status()));
	}

	let Body:Value = Response
		.json()
		.await
		.map_err(|Error| format!("gallery: search body unreadable: {Error}"))?;

	let Entries = Body
		.get("extensions")
		.and_then(Value::as_array)
		.cloned()
		.unwrap_or_default();

	let Gallery:Vec<Value> = Entries.iter().filter_map(To_Extension).collect();

	let Total = Body
		.get("totalSize")
		.and_then(Value::as_u64)
		.unwrap_or(Gallery.len() as u64);

	Ok(json!({ "galleryExtensions": Gallery, "total": Total }))
}

/// One registry entry per `publisher.name` identifier; an identifier the
/// registry does not know is skipped, never an error for the whole list.
///
/// # Errors
///
/// Returns an error string when the client cannot be built or a request fails
/// to send; per-id non-success responses and unreadable bodies are skipped.
pub async fn Query(IDs:&[String]) -> Result<Vec<Value>, String> {

	let mut Out:Vec<Value> = Vec::new();

	for ID in IDs {
		let Trimmed = ID.trim();

		if Trimmed.is_empty() {
			continue;
		}

		let (Publisher, Name) = match Trimmed.split_once('.') {
			Some(Pair) => Pair,

			None => {
				continue;
			},
		};

		let Response = Client()?
			.get(format!(
				"{}/{Publisher}/{Name}",

				Common::Probe::Gallery::Service
			))
			.send()
			.await
			.map_err(|Error| {
				format!("gallery: query '{Trimmed}' failed: {Error}")
			})?;

		if !Response.status().is_success() {
			continue;
		}

		if let Some(Extension) = To_Extension(&{
			let Eliminated:Value = match Response.json().await {
				Ok(Body) => Body,

				Err(_) => {
					continue;
				},
			};

			Eliminated
		}) {
			Out.push(Extension);
		}
	}

	Ok(Out)
}

/// The VSIX bytes for `Identifier` at `Version`, fetched whole and written
/// under `~/.fcd/cache/extensions/<publisher>.<name>-<resolved version>.vsix`.
///
/// Returns the `file://` URI component the workbench's `extensions:download`
/// caller revives. A failed fetch writes nothing.
///
/// # Errors
///
/// Returns an error string for a non-`publisher.name` identifier, client build
/// or request failure, non-success metadata status, unreadable metadata, a
/// missing download asset, or a cache directory/write failure.
pub async fn Download(Identifier:&str, Version:&str) -> Result<Value, String> {

	let (Publisher, Name) = match Identifier.trim().split_once('.') {
		Some(Pair) => Pair,

		None => {
			return Err(format!(
				"gallery: download needs a `publisher.name` identifier (got \
				 `{Identifier}`)"
			));
		},
	};

	let MetaURL = match Version.trim().is_empty() {
		true => {
			format!(
				"{}/{Publisher}/{Name}/latest",

				Common::Probe::Gallery::Service
			)
		},

		false => {
			format!(
				"{}/{Publisher}/{Name}/{}",

				Common::Probe::Gallery::Service,

				Version.trim()
			)
		},
	};

	let Response = Client()?.get(&MetaURL).send().await.map_err(|Error| {
		format!("gallery: metadata request failed: {Error}")
	})?;

	if !Response.status().is_success() {
		return Err(format!(
			"gallery: metadata answered {} for `{Identifier}`",

			Response.status()
		));
	}

	let Meta:Value = Response
		.json()
		.await
		.map_err(|Error| format!("gallery: metadata unreadable: {Error}"))?;

	let Resolved = Meta
		.get("version")
		.and_then(Value::as_str)
		.unwrap_or(Version)
		.to_string();

	let DownloadURL = Meta
		.get("files")
		.and_then(|Files| Files.get("download"))
		.and_then(Value::as_str)
		.ok_or_else(|| {
			format!("gallery: `{Identifier}` has no download asset")
		})?
		.to_string();

	let Bytes = Client()?
		.get(&DownloadURL)
		.send()
		.await
		.map_err(|Error| format!("gallery: download request failed: {Error}"))?
		.bytes()
		.await
		.map_err(|Error| {
			format!("gallery: download body unreadable: {Error}")
		})?;

	let Directory =
		crate::IPC::WindServiceHandlers::Utilities::FiddeeRoot::Fn()
			.join("cache")
			.join("extensions");

	tokio::fs::create_dir_all(&Directory)
		.await
		.map_err(|Error| format!("gallery: cache directory failed: {Error}"))?;

	let FileName = format!("{Publisher}.{Name}-{Resolved}.vsix");

	let Target:PathBuf = Directory.join(&FileName);

	tokio::fs::write(&Target, &Bytes).await.map_err(|Error| {
		format!("gallery: writing {} failed: {Error}", Target.display())
	})?;

	Ok(crate::IPC::URIComponents::FromFilePath::Fn(
		Target.to_string_lossy().to_string(),
	))
}

/// The extension control manifest: the registry publishes no blocked or
/// deprecated list through this API, so the workbench reads the empty shape.
pub fn ControlManifest() -> Value {

	json!({
		"autoUpdate": {},
		"deprecated": {},
		"malicious": [],
		"search": [],
	})
}

/// Seconds since the Unix epoch; kept for callers that need a clock reading
/// without pulling `SystemTime` into their module.
pub fn Now_Seconds() -> u64 {

	SystemTime::now()
		.duration_since(UNIX_EPOCH)
		.map(|Each| Each.as_secs())
		.unwrap_or(0)
}
