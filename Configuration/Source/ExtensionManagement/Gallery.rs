//! # LibraryMountain::ExtensionManagement::Gallery: Open VSX gallery client
//!
//! ## Contract
//!
//! - `Search(<Query>, <Offset>, <Size>) -> Result<Value, String>`: queries the
//!   Open VSX search endpoint and returns `{galleryExtensions, total}`. A blank
//!   query asks the registry for the most-installed extensions
//!   (`sortBy=downloadCount`, `sortOrder=desc`) so the workbench's default
//!   Marketplace view has content.
//! - `Search_With(<Query>, <Offset>, <Size>, <SortBy>, <SortOrder>, <Category>,
//!   <TargetPlatform>) -> Result<Value, String>`: the optioned search.
//!   `SortBy` accepts the workbench's enum spellings (`InstallCount`,
//!   `PublishedDate`, `AverageRating`, `WeightedRating`, `LastUpdatedDate`)
//!   and the registry's (`downloadCount`, `timestamp`, `averageRating`);
//!   `SortOrder` accepts `Ascending`/`Descending` or `asc`/`desc`; `Category`
//!   filters server-side; `TargetPlatform` orders every extension's `versions`
//!   so the host/requested platform build comes first (it is not sent as the
//!   registry's `targetPlatform` filter, which drops universal-only
//!   extensions). `Title`/`PublisherName` are sorted client-side on the page.
//! - `Query(<IDs>) -> Result<Vec<Value>, String>` / `Query_With(<IDs>,
//!   <Version>, <TargetPlatform>)`: fetches one registry entry per
//!   `publisher.name` identifier, skipping unknown or malformed ids. Each row
//!   lists every version the registry's `allVersions` map names and its
//!   primary version carries the host/requested platform download.
//!   `Query_Latest(<IDs>, <TargetPlatform>)` returns only the primary version
//!   per row for multi-id lookups that read `versions[0]`.
//! - `Download(<Identifier>, <Version>) -> Result<Value, String>` /
//!   `Download_With(<Identifier>, <Version>, <TargetPlatform>)`: fetches
//!   metadata, selects the platform-specific asset from the registry's
//!   `downloads` map (falling back to the universal `files.download`), writes
//!   the VSIX atomically under `<FiddeeRoot>/cache/extensions/` and returns a
//!   `file://` URI component.
//! - `Current_TargetPlatform() -> String`: the host platform in VS Code's
//!   `TargetPlatform` spelling (`win32-x64`, `darwin-arm64`, ...).
//! - `ControlManifest() -> Value`: returns the empty control-manifest shape.
//! - `Now_Seconds() -> u64`: seconds since the Unix epoch, `0` on error.
//! - Refuses an empty id, an unsafe identifier/version/platform segment (`/`,
//!   `\`, `..`, control or Windows-reserved characters) and registry, parse,
//!   missing-asset or write failures with `Err(String)` naming the step
//!   (mechanism: `Result`/`map_err`).
//!
//! ## Limits
//!
//! - `Query` skips per-id non-success responses or unreadable bodies rather
//!   than returning an error.
//! - `Search` drops entries missing `namespace` or `name`.
//! - `Download` verifies no checksum or signature. The write is staged through
//!   a sibling temporary file so a failed fetch or write leaves the previous
//!   cache file intact, but a crash between write and rename can leave the
//!   temp file and a rename failure after the replace fallback can leave no
//!   cache file.
//! - Readme/changelog text is not fetched here: the workbench's substitute
//!   gallery fetches it through `extensionsGallery.resourceUrlTemplate`.
//! - Versions other than the primary one in `versions` carry no download URL;
//!   the registry's `allVersions` map only names metadata URLs.
//! - Search rows carry only the latest version's platform variants; `Query`
//!   rows list every version from the registry's `allVersions` map.
//! - `TargetPlatform` defaults to the host platform when omitted, so a
//!   platform-specific extension gets its matching build without the caller
//!   naming the platform.

use std::{
	cmp::Ordering,
	path::PathBuf,
	sync::{
		OnceLock,
		atomic::{AtomicU64, Ordering as AtomicOrdering},
	},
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

/// Monotonic suffix for temporary cache files.
static Unique_Counter:AtomicU64 = AtomicU64::new(0);

/// A process-unique token for the atomic download temp file.
fn Unique() -> String {
	format!(
		"{}-{}",
		std::process::id(),
		Unique_Counter.fetch_add(1, AtomicOrdering::Relaxed)
	)
}

/// The host platform in VS Code's `TargetPlatform` spelling.
pub fn Current_TargetPlatform() -> String {
	let OS = match std::env::consts::OS {
		"macos" => "darwin",

		"windows" => "win32",

		Other => Other,
	};

	let Arch = match std::env::consts::ARCH {
		"aarch64" => "arm64",

		"x86_64" => "x64",

		Other => Other,
	};

	format!("{OS}-{Arch}")
}

/// Whether one registry path segment is safe to place in a URL path and a
/// cache filename: non-empty, not a dot segment, ASCII alphanumerics plus
/// `-_.+`, no separators, whitespace or control characters.
fn Is_Safe_Segment(Text:&str) -> bool {
	if Text.is_empty() || Text.len() > 128 || Text == "." || Text == ".." {
		return false;
	}

	Text.chars().all(|Character| {
		Character.is_ascii_alphanumeric()
			|| matches!(Character, '-' | '_' | '.' | '+')
	})
}

/// Normalises a requested platform: an absent/`undefined` value becomes the
/// host platform, an unsafe value falls back to the host, and a concrete value
/// is lowercased to match the registry's keys.
fn Preferred_Platform(Wanted:&str) -> String {
	let Requested = Wanted.trim().to_lowercase();

	match Requested.as_str() {
		"" | "undefined" => Current_TargetPlatform(),

		Other if Is_Safe_Segment(Other) => Other.to_string(),

		_ => Current_TargetPlatform(),
	}
}

/// Orders a version's platform row: exact match first, universal second, other
/// platforms last.
fn Platform_Rank(Platform:&str, Wanted:&str) -> u8 {
	if !Wanted.is_empty()
		&& Wanted != "undefined"
		&& Platform.eq_ignore_ascii_case(Wanted)
	{
		0
	} else if Platform.is_empty() || Platform.eq_ignore_ascii_case("universal") {
		1
	} else {
		2
	}
}

/// Compares two registry version strings (semver order: prerelease below the
/// matching release, numeric segments numerically, non-numeric lexically).
/// Shared with the scanner so duplicate-version selection uses one ordering.
pub(crate) fn Compare_Version(Left:&str, Right:&str) -> Ordering {
	let (Left_Core, Left_Pre) = match Left.split_once('-') {
		Some((Core, Pre)) => (Core, Some(Pre)),

		None => (Left, None),
	};

	let (Right_Core, Right_Pre) = match Right.split_once('-') {
		Some((Core, Pre)) => (Core, Some(Pre)),

		None => (Right, None),
	};

	let Core = Compare_Core(Left_Core, Right_Core);

	if Core != Ordering::Equal {
		return Core;
	}

	match (Left_Pre, Right_Pre) {
		(None, None) => Ordering::Equal,

		(None, Some(_)) => Ordering::Greater,

		(Some(_), None) => Ordering::Less,

		(Some(Left), Some(Right)) => Compare_Pre(Left, Right),
	}
}

/// Compares the dot-separated numeric core of two versions.
fn Compare_Core(Left:&str, Right:&str) -> Ordering {
	let mut LeftParts = Left.split('.');

	let mut RightParts = Right.split('.');

	loop {
		match (LeftParts.next(), RightParts.next()) {
			(None, None) => return Ordering::Equal,

			(None, Some(_)) => return Ordering::Less,

			(Some(_), None) => return Ordering::Greater,

			(Some(Left), Some(Right)) => {
				let Compared = match (Left.parse::<u64>(), Right.parse::<u64>())
				{
					(Ok(Left), Ok(Right)) => Left.cmp(&Right),

					_ => Left.cmp(Right),
				};

				if Compared != Ordering::Equal {
					return Compared;
				}
			},
		}
	}
}

/// Compares the prerelease suffixes of two versions.
fn Compare_Pre(Left:&str, Right:&str) -> Ordering {
	let mut LeftParts = Left.split('.');

	let mut RightParts = Right.split('.');

	loop {
		match (LeftParts.next(), RightParts.next()) {
			(None, None) => return Ordering::Equal,

			(None, Some(_)) => return Ordering::Less,

			(Some(_), None) => return Ordering::Greater,

			(Some(Left), Some(Right)) => {
				let Compared = match (Left.parse::<u64>(), Right.parse::<u64>())
				{
					(Ok(Left), Ok(Right)) => Left.cmp(&Right),

					(Ok(_), Err(_)) => Ordering::Less,

					(Err(_), Ok(_)) => Ordering::Greater,

					(Err(_), Err(_)) => Left.cmp(Right),
				};

				if Compared != Ordering::Equal {
					return Compared;
				}
			},
		}
	}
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

/// One row of the gallery `versions` array.
fn Version_Row(Version:&str, TargetPlatform:&str, Download:&str) -> Value {
	let Files = match Download.is_empty() {
		true => Vec::new(),

		false => vec![json!({
			"assetType": "Microsoft.VisualStudio.Services.VSIXPackage",
			"source": Download,
		})],
	};

	json!({
		"assetUri": Download,
		"fallbackAssetUri": Download,
		"files": Files,
		"properties": [],
		"targetPlatform": TargetPlatform,
		"version": Version,
	})
}

/// Sorts version rows newest first and, within one version, preferred platform
/// first, then removes duplicate `version@targetPlatform` rows.
fn Sort_Versions(Rows:&mut Vec<Value>, Preferred:&str) {
	Rows.sort_by(|Left, Right| {
		let Left_Version = Left
			.get("version")
			.and_then(Value::as_str)
			.unwrap_or("");

		let Right_Version = Right
			.get("version")
			.and_then(Value::as_str)
			.unwrap_or("");

		let Left_Platform = Left
			.get("targetPlatform")
			.and_then(Value::as_str)
			.unwrap_or("universal");

		let Right_Platform = Right
			.get("targetPlatform")
			.and_then(Value::as_str)
			.unwrap_or("universal");

		Compare_Version(Right_Version, Left_Version)
			.then_with(|| {
				Platform_Rank(Left_Platform, Preferred)
					.cmp(&Platform_Rank(Right_Platform, Preferred))
			})
			.then_with(|| Left_Platform.cmp(Right_Platform))
	});

	let mut Seen = std::collections::HashSet::new();

	Rows.retain(|Row| {
		let Key = format!(
			"{}@{}",
			Row.get("version").and_then(Value::as_str).unwrap_or(""),
			Row.get("targetPlatform")
				.and_then(Value::as_str)
				.unwrap_or("")
		);

		Seen.insert(Key)
	});
}

/// The `versions` array of a search entry: every row of `allVersions` when the
/// registry sent one (we request `includeAllVersions=true`), else the entry's
/// own version.
fn Search_Versions(Entry:&Value, Preferred:&str) -> Vec<Value> {
	let mut Rows:Vec<Value> = Vec::new();

	if let Some(All) = Entry.get("allVersions").and_then(Value::as_array) {
		// Find the newest version first so only that version's platform rows
		// are materialised; a popular extension can have hundreds of versions
		// and thousands of platform rows.
		let mut Latest = String::new();

		for Each in All {
			let Version = Each.get("version").and_then(Value::as_str).unwrap_or("");

			if Version.is_empty() || !Is_Safe_Segment(Version) {
				continue;
			}

			if Latest.is_empty()
				|| Compare_Version(Version, &Latest) == Ordering::Greater
			{
				Latest = Version.to_string();
			}
		}

		for Each in All {
			let Version = Each.get("version").and_then(Value::as_str).unwrap_or("");

			if Version != Latest {
				continue;
			}

			let Platform = Each
				.get("targetPlatform")
				.and_then(Value::as_str)
				.unwrap_or("universal");

			let Download = Each
				.get("files")
				.and_then(|Files| Files.get("download"))
				.and_then(Value::as_str)
				.unwrap_or("");

			Rows.push(Version_Row(Version, Platform, Download));
		}
	}

	if Rows.is_empty() {
		let Version = Entry.get("version").and_then(Value::as_str).unwrap_or("");

		if !Version.is_empty() && Is_Safe_Segment(Version) {
			let Platform = Entry
				.get("targetPlatform")
				.and_then(Value::as_str)
				.unwrap_or("universal");

			let Download = Entry
				.get("files")
				.and_then(|Files| Files.get("download"))
				.and_then(Value::as_str)
				.unwrap_or("");

			Rows.push(Version_Row(Version, Platform, Download));
		}
	}

	Sort_Versions(&mut Rows, Preferred);

	Rows
}

/// The `versions` array of a detail entry: the primary version (with the
/// selected platform download) first, then every other version named by
/// `allVersions` without a download URL.
fn Detail_Versions(
	Meta:&Value,
	Preferred:&str,
	Download:&str,
	Platform:&str,
	Include_All:bool,
) -> Vec<Value> {
	let Primary = Meta.get("version").and_then(Value::as_str).unwrap_or("");

	let mut Rows:Vec<Value> = Vec::new();

	if !Primary.is_empty() && Is_Safe_Segment(Primary) {
		Rows.push(Version_Row(Primary, Platform, Download));
	}

	if Include_All {
		if let Some(All) = Meta.get("allVersions").and_then(Value::as_object) {
			for Version in All.keys() {
				if Version == "latest"
					|| Version == "pre-release"
					|| Version == Primary
					|| !Is_Safe_Segment(Version)
				{
					continue;
				}

				Rows.push(Version_Row(Version, "universal", ""));
			}
		}
	}

	Sort_Versions(&mut Rows, Preferred);

	// A version-pinned lookup must keep the requested version first even when
	// a newer version exists in `allVersions`.
	if !Primary.is_empty() {
		if let Some(Index) = Rows.iter().position(|Row| {
			Row.get("version").and_then(Value::as_str) == Some(Primary)
				&& Row.get("targetPlatform").and_then(Value::as_str)
					== Some(Platform)
		}) {
			let Primary_Row = Rows.remove(Index);

			Rows.insert(0, Primary_Row);
		}
	}

	Rows
}

/// The metadata every gallery extension row carries, shared by the search and
/// detail mappers.
fn Extension_Shape(
	Namespace:&str,
	Name:&str,
	Entry:&Value,
	Versions:Vec<Value>,
) -> Value {
	let Icon = Entry
		.get("files")
		.and_then(|Files| Files.get("icon"))
		.and_then(Value::as_str)
		.unwrap_or("");

	let Display =
		Entry.get("displayName").and_then(Value::as_str).unwrap_or(Name);

	let Description =
		Entry.get("description").and_then(Value::as_str).unwrap_or("");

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

	let Target = Entry
		.get("targetPlatform")
		.and_then(Value::as_str)
		.unwrap_or("universal");

	json!({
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
		"targetPlatform": Target,
		"versions": Versions,
	})
}

/// One search entry mapped to the gallery extension shape the workbench
/// revives (`identifier`, `publisher`, `versions`, display metadata).
fn To_Extension(Entry:&Value, Preferred:&str) -> Option<Value> {
	let Namespace = Entry.get("namespace")?.as_str()?;

	let Name = Entry.get("name")?.as_str()?;

	if !Is_Safe_Segment(Namespace) || !Is_Safe_Segment(Name) {
		return None;
	}

	let Versions = Search_Versions(Entry, Preferred);

	Some(Extension_Shape(Namespace, Name, Entry, Versions))
}

/// One detail entry mapped to the same shape; the primary version carries the
/// platform-selected download.
fn Detail_Extension(
	Meta:&Value,
	Preferred:&str,
	Download:&str,
	Platform:&str,
	Include_All:bool,
) -> Option<Value> {
	let Namespace = Meta.get("namespace")?.as_str()?;

	let Name = Meta.get("name")?.as_str()?;

	if !Is_Safe_Segment(Namespace) || !Is_Safe_Segment(Name) {
		return None;
	}

	let Versions =
		Detail_Versions(Meta, Preferred, Download, Platform, Include_All);

	Some(Extension_Shape(Namespace, Name, Meta, Versions))
}

/// Selects the download URL for `Wanted` (or the host platform) from a detail
/// response: the registry's `downloads` map names platform-specific assets and
/// `files.download` is the universal fallback.
fn Select_Download(Meta:&Value, Wanted:&str) -> Result<(String, String), String> {
	let Preferred = Preferred_Platform(Wanted);

	if Preferred != "universal" {
		if let Some(URL) = Meta
			.get("downloads")
			.and_then(|Downloads| Downloads.get(Preferred.as_str()))
			.and_then(Value::as_str)
		{
			if !URL.is_empty() {
				return Ok((URL.to_string(), Preferred));
			}
		}
	}

	let URL = Meta
		.get("files")
		.and_then(|Files| Files.get("download"))
		.and_then(Value::as_str)
		.unwrap_or("");

	if URL.is_empty() {
		return Err(String::from(
			"gallery: extension has no download asset",
		));
	}

	let Platform = Meta
		.get("targetPlatform")
		.and_then(Value::as_str)
		.filter(|Each| Is_Safe_Segment(*Each))
		.unwrap_or("universal");

	Ok((URL.to_string(), Platform.to_string()))
}

/// Maps a workbench `SortBy` value (or a registry spelling) to the Open VSX
/// `sortBy` parameter; `None` leaves the registry's relevance order.
fn Normalize_SortBy(SortBy:&str) -> Option<&'static str> {
	match SortBy.trim() {
		"LastUpdatedDate" | "PublishedDate" | "timestamp" | "updateDate" => {
			Some("timestamp")
		},

		"InstallCount" | "downloadCount" | "installs" => Some("downloadCount"),

		"AverageRating" | "WeightedRating" | "averageRating" | "rating" => {
			Some("averageRating")
		},

		_ => None,
	}
}

/// Maps a workbench `SortOrder` enum/name to the registry's `asc`/`desc`.
fn Normalize_SortOrder(SortOrder:&str) -> Option<&'static str> {
	match SortOrder.trim() {
		"Ascending" | "asc" | "1" => Some("asc"),

		"Descending" | "desc" | "2" => Some("desc"),

		_ => None,
	}
}

/// The client-side sort field for the two `SortBy` values Open VSX does not
/// sort by.
fn Client_Sort_Key(SortBy:&str) -> Option<&'static str> {
	match SortBy.trim() {
		"Title" | "title" | "name" => Some("displayName"),

		"PublisherName" | "publisher" => Some("publisherDisplayName"),

		_ => None,
	}
}

/// Lowercased text of one field, for client-side ordering.
fn Sort_Value(Extension:&Value, Key:&str) -> String {
	Extension
		.get(Key)
		.and_then(Value::as_str)
		.unwrap_or("")
		.to_lowercase()
}

/// Free-text gallery search: `{ galleryExtensions, total }`.
///
/// An empty query asks the registry for the most-installed extensions (the
/// workbench's default Marketplace view).
///
/// # Errors
///
/// Returns an error string when the client cannot be built, the request fails,
/// the status is not successful, or the body is unreadable.
pub async fn Search(Query:&str, Offset:u64, Size:u64) -> Result<Value, String> {
	Search_With(Query, Offset, Size, "", "", "", "").await
}

/// Optioned gallery search; see the module contract for the option spellings.
///
/// # Errors
///
/// Same as `Search`.
pub async fn Search_With(
	Query:&str,
	Offset:u64,
	Size:u64,
	SortBy:&str,
	SortOrder:&str,
	Category:&str,
	TargetPlatform:&str,
) -> Result<Value, String> {
	// A blank query is the workbench's default Marketplace view, not a
	// "nothing to search" sentinel: ask the registry for the most-installed
	// extensions unless the caller named a sort.
	let (Effective_SortBy, mut Effective_SortOrder) = match (
		Query.trim().is_empty() && SortBy.trim().is_empty(),
		SortOrder.trim().is_empty(),
	) {
		(true, true) => ("downloadCount", "desc"),

		(true, false) => ("downloadCount", SortOrder),

		_ => (SortBy, SortOrder),
	};

	// Count/rating/date sorts are most useful newest/highest first when the
	// caller did not name an order.
	if Effective_SortOrder.trim().is_empty()
		&& matches!(
			Normalize_SortBy(Effective_SortBy),
			Some("downloadCount" | "averageRating" | "timestamp")
		)
	{
		Effective_SortOrder = "desc";
	}

	// Text sorts read naturally A→Z when the caller did not name an order.
	if Effective_SortOrder.trim().is_empty()
		&& Client_Sort_Key(Effective_SortBy).is_some()
	{
		Effective_SortOrder = "asc";
	}

	let mut Endpoint = url::Url::parse(&format!(
		"{}/-/search",
		Common::Probe::Gallery::Service
	))
	.map_err(|Error| format!("gallery: invalid search URL: {Error}"))?;

	{
		let mut Pairs = Endpoint.query_pairs_mut();

		Pairs
			.append_pair("query", Query)
			.append_pair("offset", &Offset.to_string())
			.append_pair("size", &Size.to_string())
			.append_pair("includeAllVersions", "true");

		if let Some(Sort) = Normalize_SortBy(Effective_SortBy) {
			Pairs.append_pair("sortBy", Sort);
		}

		if let Some(Order) = Normalize_SortOrder(Effective_SortOrder) {
			Pairs.append_pair("sortOrder", Order);
		}

		if !Category.trim().is_empty() {
			Pairs.append_pair("category", Category.trim());
		}

	}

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

	let Preferred = Preferred_Platform(TargetPlatform);

	let mut Gallery:Vec<Value> = Entries
		.iter()
		.filter_map(|Entry| To_Extension(Entry, &Preferred))
		.collect();

	if let Some(Key) = Client_Sort_Key(Effective_SortBy) {
		let Descending = !matches!(
			Normalize_SortOrder(Effective_SortOrder),
			Some("asc")
		);

		Gallery.sort_by(|Left, Right| {
			let Compared = Sort_Value(Left, Key).cmp(&Sort_Value(Right, Key));

			match Descending {
				true => Compared.reverse(),

				false => Compared,
			}
		});
	}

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
	Query_With(IDs, "", "").await
}

/// Identifier query with an optional version and target platform. The
/// workbench's substitute gallery calls this with identifiers only; the
/// version/platform arguments serve callers that already know them.
///
/// # Errors
///
/// Returns an error string for an unsafe requested version or when the client
/// cannot be built; per-id failures are skipped.
pub async fn Query_With(
	IDs:&[String],
	Version:&str,
	TargetPlatform:&str,
) -> Result<Vec<Value>, String> {
	Query_Internal(IDs, Version, TargetPlatform, true).await
}

/// Identifier query that returns only the primary version per id, for
/// multi-id `getExtensions` lookups whose consumers only read `versions[0]`.
///
/// # Errors
///
/// Same as `Query_With`.
pub async fn Query_Latest(
	IDs:&[String],
	TargetPlatform:&str,
) -> Result<Vec<Value>, String> {
	Query_Internal(IDs, "", TargetPlatform, false).await
}

/// Shared identifier query; `Include_All_Versions` controls whether each row
/// lists the registry's full `allVersions` map or only the primary version.
async fn Query_Internal(
	IDs:&[String],
	Version:&str,
	TargetPlatform:&str,
	Include_All_Versions:bool,
) -> Result<Vec<Value>, String> {
	let mut Out:Vec<Value> = Vec::new();

	let Requested_Version = Version.trim();

	if !Requested_Version.is_empty() && !Is_Safe_Segment(Requested_Version) {
		return Err(format!(
			"gallery: invalid version `{Requested_Version}`"
		));
	}

	let Preferred = Preferred_Platform(TargetPlatform);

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

		if !Is_Safe_Segment(Publisher) || !Is_Safe_Segment(Name) {
			continue;
		}

		let Endpoint = match Requested_Version.is_empty() {
			true => format!(
				"{}/{Publisher}/{Name}",
				Common::Probe::Gallery::Service
			),

			false => format!(
				"{}/{Publisher}/{Name}/{Requested_Version}",
				Common::Probe::Gallery::Service
			),
		};

		let mut Response = Client()?.get(Endpoint).send().await.map_err(|Error| {
			format!("gallery: query '{Trimmed}' failed: {Error}")
		})?;

		if !Response.status().is_success() && Preferred != "universal" {
			let PlatformEndpoint = match Requested_Version.is_empty() {
				true => format!(
					"{}/{Publisher}/{Name}/{Preferred}/latest",
					Common::Probe::Gallery::Service
				),

				false => format!(
					"{}/{Publisher}/{Name}/{Preferred}/{Requested_Version}",
					Common::Probe::Gallery::Service
				),
			};

			if let Ok(Retry) = Client()?.get(&PlatformEndpoint).send().await {
				if Retry.status().is_success() {
					Response = Retry;
				}
			}
		}

		if !Response.status().is_success() {
			continue;
		}

		let Body:Value = match Response.json().await {
			Ok(Body) => Body,

			Err(_) => {
				continue;
			},
		};

		let (Download, Platform) = match Select_Download(&Body, &Preferred) {
			Ok(Pair) => Pair,

			Err(_) => {
				continue;
			},
		};

		if let Some(Extension) =
			Detail_Extension(
				&Body,
				&Preferred,
				&Download,
				&Platform,
				Include_All_Versions,
			)
		{
			Out.push(Extension);
		}
	}

	Ok(Out)
}

/// The VSIX bytes for `Identifier` at `Version`, fetched whole and written
/// under `<FiddeeRoot>/cache/extensions/` with the platform-selected asset.
///
/// Returns the `file://` URI component the workbench's `extensions:download`
/// caller revives. A failed fetch or write leaves the previous cache file
/// intact.
///
/// # Errors
///
/// Returns an error string for a non-`publisher.name` identifier, an unsafe
/// identifier/version segment, client build or request failure, non-success
/// metadata status, unreadable metadata, a missing download asset, or a cache
/// directory/write failure.
pub async fn Download(Identifier:&str, Version:&str) -> Result<Value, String> {
	Download_With(Identifier, Version, "").await
}

/// Platform-aware download; see `Download`.
///
/// # Errors
///
/// Same as `Download`.
pub async fn Download_With(
	Identifier:&str,
	Version:&str,
	TargetPlatform:&str,
) -> Result<Value, String> {
	let Trimmed = Identifier.trim();

	let (Publisher, Name) = match Trimmed.split_once('.') {
		Some(Pair) => Pair,

		None => {
			return Err(format!(
				"gallery: download needs a `publisher.name` identifier (got \
				 `{Identifier}`)"
			));
		},
	};

	if !Is_Safe_Segment(Publisher) || !Is_Safe_Segment(Name) {
		return Err(format!(
			"gallery: unsafe extension identifier `{Identifier}`"
		));
	}

	let Requested_Version = Version.trim();

	if !Requested_Version.is_empty() && !Is_Safe_Segment(Requested_Version) {
		return Err(format!(
			"gallery: unsafe version `{Requested_Version}` for `{Identifier}`"
		));
	}

	let MetaURL = match Requested_Version.is_empty() {
		true => {
			format!(
				"{}/{Publisher}/{Name}/latest",
				Common::Probe::Gallery::Service
			)
		},

		false => {
			format!(
				"{}/{Publisher}/{Name}/{Requested_Version}",
				Common::Probe::Gallery::Service
			)
		},
	};

	let Requested_Platform = Preferred_Platform(TargetPlatform);

	let mut Response = Client()?.get(&MetaURL).send().await.map_err(|Error| {
		format!("gallery: metadata request failed: {Error}")
	})?;

	if !Response.status().is_success() && Requested_Platform != "universal" {
		let PlatformURL = match Requested_Version.is_empty() {
			true => format!(
				"{}/{Publisher}/{Name}/{Requested_Platform}/latest",
				Common::Probe::Gallery::Service
			),

			false => format!(
				"{}/{Publisher}/{Name}/{Requested_Platform}/{Requested_Version}",
				Common::Probe::Gallery::Service
			),
		};

		if let Ok(Retry) = Client()?.get(&PlatformURL).send().await {
			if Retry.status().is_success() {
				Response = Retry;
			}
		}
	}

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

	let (DownloadURL, Platform) = Select_Download(&Meta, TargetPlatform)
		.map_err(|Error| format!("{Error} for `{Identifier}`"))?;

	let Resolved = Meta
		.get("version")
		.and_then(Value::as_str)
		.unwrap_or(Requested_Version)
		.to_string();

	if Resolved.is_empty() || !Is_Safe_Segment(&Resolved) {
		return Err(format!(
			"gallery: unsafe resolved version for `{Identifier}`"
		));
	}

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

	let Suffix = match Platform.as_str() {
		"universal" | "" | "undefined" => String::new(),

		Other => format!("@{Other}"),
	};

	let FileName = format!("{Publisher}.{Name}-{Resolved}{Suffix}.vsix");

	let Target:PathBuf = Directory.join(&FileName);

	let Temp = Directory.join(format!(".{FileName}.{}.tmp", Unique()));

	tokio::fs::write(&Temp, &Bytes).await.map_err(|Error| {
		format!("gallery: writing {} failed: {Error}", Temp.display())
	})?;

	if let Err(First) = tokio::fs::rename(&Temp, &Target).await {
		// Windows refuses to rename onto an existing file; replace the cache
		// file once, keeping the previous content until the new write is
		// complete.
		let _ = tokio::fs::remove_file(&Target).await;

		if let Err(Second) = tokio::fs::rename(&Temp, &Target).await {
			let _ = tokio::fs::remove_file(&Temp).await;

			return Err(format!(
				"gallery: writing {} failed: {First}; retry: {Second}",
				Target.display()
			));
		}
	}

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

/// Proves segment validation, version ordering and platform preference.
#[cfg(test)]
mod Test {
	use std::cmp::Ordering;

	use super::*;

	/// Path separators, dot segments and reserved characters never reach a URL
	/// path or cache filename.
	#[test]
	fn rejects_unsafe_segments() {
		assert!(Is_Safe_Segment("publisher"));

		assert!(Is_Safe_Segment("my-ext.v2"));

		assert!(Is_Safe_Segment("1.2.3-beta+build"));

		assert!(!Is_Safe_Segment(""));

		assert!(!Is_Safe_Segment(".."));

		assert!(!Is_Safe_Segment("../evil"));

		assert!(!Is_Safe_Segment("a/b"));

		assert!(!Is_Safe_Segment("a\\b"));

		assert!(!Is_Safe_Segment("a b"));
	}

	/// Numeric cores compare numerically, prereleases sort below their release.
	#[test]
	fn compares_versions_in_semver_order() {
		assert_eq!(Compare_Version("1.10.0", "1.9.0"), Ordering::Greater);

		assert_eq!(Compare_Version("2.0.0", "2.0.0-beta"), Ordering::Greater);

		assert_eq!(
			Compare_Version("2.0.0-beta.2", "2.0.0-beta.10"),
			Ordering::Less
		);

		assert_eq!(Compare_Version("1.0.0", "1.0.0"), Ordering::Equal);
	}

	/// The exact platform wins, universal is the fallback, other platforms lose.
	#[test]
	fn prefers_requested_platform_then_universal() {
		assert_eq!(Platform_Rank("win32-x64", "win32-x64"), 0);

		assert_eq!(Platform_Rank("universal", "win32-x64"), 1);

		assert_eq!(Platform_Rank("linux-x64", "win32-x64"), 2);
	}
}
