//! # LibraryMountain::IPC::WindServiceHandlers::Extensions::GalleryManifest: extension gallery channel family
//!
//! ## Contract
//!
//! - `Route(Command, Arguments) -> Option<Result<Value, String>>`: async
//!   dispatcher for the `extensionGallery:*` and `extensionsGallery:*`
//!   families; the prefix is stripped and the subcommand decides:
//!   - `getManifest`: with an extension identifier, downloads the VSIX through
//!     `ExtensionManagement::Gallery::Download_With_Options` and answers the
//!     parsed `extension/package.json` via `VSIXInstaller::ReadFullManifest`;
//!     with a local VSIX path, delegates to
//!     `Extension::ExtensionGetManifest::Fn`; with no identifier or path,
//!     answers the static `extensionsGallery` object from the application
//!     root's `product.json`;
//!   - `getExtensions` / `query`: identifier list (array, strings or
//!     identifier envelopes) through `Gallery::Query_Latest_Options` for
//!     multiple ids and `Gallery::Query_With_Options` for one, forwarding
//!     `targetPlatform` and `Query_Options`;
//!   - `search`: `Gallery::Search_With_Options` with the workbench's
//!     positional `[text, pageSize, offset, ...]` shape or one options object;
//!   - `download`: `Gallery::Download_With_Options`;
//!   - `getTargetPlatform`: `Gallery::Current_TargetPlatform()`;
//!   - `getExtensionsControlManifest`: `Gallery::ControlManifest()`;
//!   - `getGalleryManifest`: the static `extensionsGallery` product object;
//!   - `getReadme` / `getChangelog`: fetch `README.md` / `CHANGELOG.md` from
//!     the gallery asset endpoint (the product's `extensionsGallery.
//!     resourceUrlTemplate` when configured, else the Open VSX
//!     `{service}/{publisher}/{name}/{version}/file/{path}` layout) and answer
//!     the text;
//!   - `getAsset` / `getAssetUri`: fetch (or answer the URL of) one asset path
//!     named by `path`/`assetPath`/`file` on the first object (with an
//!     optional object `version`) or by the positional `[identifier, path]` /
//!     `[identifier, version, path]` shape;
//!   - `reportStatistic` / `reportStatistics`: best-effort no-op (`null`),
//!     aligned with the Rest gallery substitute;
//!   - `getStatistics`: explicit error because Open VSX exposes no statistics
//!     endpoint;
//!   - unknown subcommands return `None`.
//! - `MUST` forward `productVersion`/`preRelease`/`compatible` options through
//!   `Gallery::Query_Options::From_Args`.
//!
//! ## Limits
//!
//! - `getManifest` for a gallery identifier downloads the VSIX into
//!   `<FiddeeRoot>/cache/extensions/` before reading the manifest; it does not
//!   fetch the manifest asset directly from the registry.
//! - Readme/changelog/asset fetches read the registry file through the
//!   configured resource template; they do not read the downloaded VSIX and do
//!   not cache. `reportStatistic` is a no-op (no telemetry is sent) and
//!   `getStatistics` refuses with an explicit error; per-asset requests with
//!   no `path` also refuse with an explicit error.
//! - `getManifest`/`getGalleryManifest` refuse with an error naming the
//!   missing configuration when `product.json` has no `extensionsGallery`
//!   object.
//! - The static gallery object is read from `product.json`; the process-local
//!   `extensionGalleryManifest` store is not consulted.

use serde_json::{Value, json};

use crate::ExtensionManagement::Gallery;

/// The subcommand after either gallery prefix.
fn Subcommand(Command:&str) -> &str {
	Command
		.strip_prefix("extensionGallery:")
		.or_else(|| Command.strip_prefix("extensionsGallery:"))
		.unwrap_or("")
}

/// The `extensionsGallery` object from the application root's `product.json`.
fn Product_Gallery() -> Option<Value> {
	let Root =
		crate::IPC::WindServiceHandlers::Utilities::ApplicationRoot::Get::Fn()?;

	let Text = std::fs::read_to_string(
		std::path::Path::new(&Root).join("product.json"),
	)
	.ok()?;

	let Parsed:Value = serde_json::from_str(&Text).ok()?;

	Parsed.get("extensionsGallery").cloned()
}

/// Whether one identifier/version/path segment is safe to place in a gallery
/// asset URL. Paths may contain `/` separators; no segment may contain `..`.
fn Safe_Asset_Segment(Text:&str, Allow_Slashes:bool) -> bool {
	if Text.is_empty() || Text.contains("..") {
		return false;
	}

	Text.chars().all(|Character| {
		Character.is_ascii_alphanumeric()
			|| matches!(Character, '.' | '-' | '_' | '+')
			|| (Allow_Slashes && Character == '/')
	})
}

/// The gallery asset URL for one `publisher.name` identifier, version and
/// asset path. Uses `extensionsGallery.resourceUrlTemplate` when product.json
/// names one, else the Open VSX file endpoint layout.
fn Asset_URL(
	Identifier:&str,

	Version:&str,

	Path:&str,
) -> Result<String, String> {
	let (Publisher, Name) = Identifier.split_once('.').ok_or_else(|| {
		format!(
			"extensionGallery: `{Identifier}` is not a `publisher.name` \
			 identifier"
		)
	})?;

	let Version = match Version.trim() {
		"" => "latest",

		Value => Value,
	};

	if !Safe_Asset_Segment(Publisher, false)
		|| !Safe_Asset_Segment(Name, false)
	{
		return Err(format!(
			"extensionGallery: unsafe extension identifier `{Identifier}`"
		));
	}

	if !Safe_Asset_Segment(Version, false) {
		return Err(format!("extensionGallery: unsafe version `{Version}`"));
	}

	if !Safe_Asset_Segment(Path, true) {
		return Err(format!("extensionGallery: unsafe asset path `{Path}`"));
	}

	let Template = Product_Gallery()
		.and_then(|Gallery| {
			Gallery
				.get("resourceUrlTemplate")
				.and_then(Value::as_str)
				.map(str::to_string)
		})
		.unwrap_or_else(|| {
			format!(
				"{}/{{publisher}}/{{name}}/{{version}}/file/{{path}}",
				Common::Probe::Gallery::Service
			)
		});

	Ok(Template
		.replace("{publisher}", Publisher)
		.replace("{name}", Name)
		.replace("{version}", Version)
		.replace("{path}", Path))
}

/// The extension identifier an asset request names, or an explicit error.
fn Asset_Identifier(
	Arguments:&[Value],

	Method:&str,
) -> Result<String, String> {
	Arguments
		.first()
		.and_then(Identifier_From_Value)
		.ok_or_else(|| {
			format!(
				"extensionGallery:{Method} requires a publisher.name extension \
				 identifier"
			)
		})
}

/// The identifier, version and asset path of a `getAsset`/`getAssetUri`
/// request. Object form: `{ id | identifier | publisher+name, version?, path |
/// assetPath | file }`; positional form: `[identifier, path]` (latest) or
/// `[identifier, version, path]`.
fn Asset_Request(
	Arguments:&[Value],

	Method:&str,
) -> Result<(String, String, String), String> {
	let Identifier = Asset_Identifier(Arguments, Method)?;

	if let Some(First) =
		Arguments.first().filter(|First| First.is_object())
	{
		let Version = First
			.get("version")
			.and_then(Value::as_str)
			.unwrap_or("")
			.to_string();

		let Path = First
			.get("path")
			.or_else(|| First.get("assetPath"))
			.or_else(|| First.get("file"))
			.and_then(Value::as_str)
			.filter(|Text| !Text.is_empty())
			.ok_or_else(|| {
				format!("extensionGallery:{Method} requires an asset path")
			})?
			.to_string();

		return Ok((Identifier, Version, Path));
	}

	let Path = match Arguments.len() {
		2 => Arguments.get(1).and_then(Value::as_str),

		3 => Arguments.get(2).and_then(Value::as_str),

		_ => None,
	}
	.filter(|Text| !Text.is_empty())
	.ok_or_else(|| {
		format!("extensionGallery:{Method} requires an asset path")
	})?
	.to_string();

	let Version = match Arguments.len() {
		3 => Arguments
			.get(1)
			.and_then(Value::as_str)
			.unwrap_or("")
			.to_string(),

		_ => String::new(),
	};

	Ok((Identifier, Version, Path))
}

/// Fetches one asset URL and returns its body text.
async fn Fetch_Asset_Text(URL:&str, Method:&str) -> Result<String, String> {
	let Client = reqwest::Client::builder()
		.user_agent(format!("Land/{}", env!("CARGO_PKG_VERSION")))
		.build()
		.map_err(|Error| {
			format!("extensionGallery:{Method}: client build failed: {Error}")
		})?;

	let Response = Client.get(URL).send().await.map_err(|Error| {
		format!("extensionGallery:{Method}: asset request failed: {Error}")
	})?;

	if !Response.status().is_success() {
		return Err(format!(
			"extensionGallery:{Method}: asset answered {} for {}",
			Response.status(),
			URL
		));
	}

	Response.text().await.map_err(|Error| {
		format!("extensionGallery:{Method}: asset unreadable: {Error}")
	})
}

/// `getReadme`/`getChangelog`: fetch one known asset path and answer its text.
async fn Asset_Text(
	Arguments:&[Value],

	Method:&str,

	Path:&str,
) -> Result<Value, String> {
	let Identifier = Asset_Identifier(Arguments, Method)?;

	let Version = Version_From_Args(Arguments);

	let URL = Asset_URL(&Identifier, &Version, Path)?;

	let Text = Fetch_Asset_Text(&URL, Method).await?;

	Ok(json!(Text))
}

/// `getAsset`: fetch the named asset path and answer its text.
async fn Asset_Get(Arguments:&[Value]) -> Result<Value, String> {
	let (Identifier, Version, Path) = Asset_Request(Arguments, "getAsset")?;

	let URL = Asset_URL(&Identifier, &Version, &Path)?;

	let Text = Fetch_Asset_Text(&URL, "getAsset").await?;

	Ok(json!(Text))
}

/// `getAssetUri`: answer the resolved asset URL without fetching it.
fn Asset_Uri(Arguments:&[Value]) -> Result<Value, String> {
	let (Identifier, Version, Path) =
		Asset_Request(Arguments, "getAssetUri")?;

	Asset_URL(&Identifier, &Version, &Path).map(|URL| json!(URL))
}

/// The extension identifier one value names: a string, its `id` field, its
/// `identifier.id` envelope, a `publisher.publisherName` + `name` pair or an
/// `extension` wrapper around any of those.
fn Identifier_From_Value(Value:&Value) -> Option<String> {
	match Value {
		Value::String(ID) => Some(ID.clone()),

		Other => {
			if let Some(ID) = Other.get("id").and_then(Value::as_str) {
				return Some(ID.to_string());
			}

			if let Some(ID) = Other
				.get("identifier")
				.and_then(|Identifier| Identifier.get("id"))
				.and_then(Value::as_str)
			{
				return Some(ID.to_string());
			}

			if let (Some(Publisher), Some(Name)) = (
				Other
					.get("publisher")
					.and_then(|Publisher| {
						Publisher.get("publisherName")
					})
					.and_then(Value::as_str),
				Other.get("name").and_then(Value::as_str),
			) {
				return Some(format!("{Publisher}.{Name}"));
			}

			Other.get("extension").and_then(Identifier_From_Value)
		},
	}
}

/// Every extension identifier an argument list names: bare strings, arrays,
/// identifier envelopes or an options object carrying `ids`.
fn Identifiers_From_Args(Arguments:&[Value]) -> Vec<String> {
	let mut Out:Vec<String> = Vec::new();

	for Each in Arguments {
		match Each {
			Value::String(ID) => Out.push(ID.clone()),

			Value::Array(Items) => {
				for Item in Items {
					if let Some(ID) = Identifier_From_Value(Item) {
						Out.push(ID);
					}
				}
			},

			Value::Object(Options) => {
				match Options.get("ids").and_then(Value::as_array) {
					Some(Items) => {
						for Item in Items {
							if let Some(ID) = Identifier_From_Value(Item) {
								Out.push(ID);
							}
						}
					},

					None => {
						if let Some(ID) = Identifier_From_Value(Each) {
							Out.push(ID);
						}
					},
				}
			},

			_ => {},
		}
	}

	Out
}

/// The version one download/manifest argument names: a bare string in the
/// second slot or the `version` field of an extension envelope.
fn Version_From_Args(Arguments:&[Value]) -> String {
	match Arguments.get(1) {
		Some(Value::String(Version)) => Version.clone(),

		_ => Arguments
			.first()
			.and_then(|Each| Each.get("version"))
			.and_then(Value::as_str)
			.unwrap_or("")
			.to_string(),
	}
}

/// The requested target platform from the first envelope/options object that
/// names one, else a bare third argument.
fn Target_Platform_From_Args(Arguments:&[Value]) -> String {
	for Each in Arguments {
		if let Some(Text) = Each
			.get("properties")
			.and_then(|Properties| Properties.get("targetPlatform"))
			.or_else(|| Each.get("targetPlatform"))
			.and_then(Value::as_str)
			.filter(|Text| !Text.is_empty())
		{
			return Text.to_string();
		}
	}

	Arguments
		.get(2)
		.and_then(Value::as_str)
		.unwrap_or("")
		.to_string()
}

/// The text of a string argument, or the empty string for any other shape.
fn Text_Of(Value:&Value) -> String {
	Value.as_str().unwrap_or("").to_string()
}

/// The sort order of an argument: an enum name, `asc`/`desc`, or the numeric
/// `SortOrder` value (`1` ascending, `2` descending).
fn Sort_Order_Text(Value:&Value) -> String {
	match Value {
		Value::String(Text) => Text.clone(),

		Value::Number(Number) => match Number.as_u64() {
			Some(1) => String::from("asc"),

			Some(2) => String::from("desc"),

			_ => String::new(),
		},

		_ => String::new(),
	}
}

/// Whether a string looks like a VS Code `TargetPlatform` value rather than a
/// category name; lets a positional `[..., category, targetPlatform]` list
/// also accept `[..., targetPlatform]` without the category slot.
fn Looks_Like_Platform(Text:&str) -> bool {
	let Lower = Text.trim().to_lowercase();

	matches!(Lower.as_str(), "universal" | "undefined" | "web")
		|| [
			"win32-",
			"darwin-",
			"linux-",
			"alpine-",
			"freebsd-",
		]
		.iter()
		.any(|Prefix| Lower.starts_with(*Prefix))
}

/// The search query, paging and options of the gallery `search` subcommand.
/// Accepts one options object (`text`/`query`, `pageSize`/`size`, `offset`,
/// `sortBy`, `sortOrder`, `category`, `targetPlatform`), the workbench
/// positional `[text, pageSize, offset, sortBy, sortOrder, category,
/// targetPlatform]` shape, or an options object in slot 3.
fn Search_Params(
	Arguments:&[Value],
) -> (String, u64, u64, String, String, String, String) {
	if let Some(Value::Object(Options)) = Arguments.first() {
		let Query = Options
			.get("text")
			.or_else(|| Options.get("query"))
			.and_then(Value::as_str)
			.unwrap_or("")
			.to_string();

		let Size = Options
			.get("pageSize")
			.or_else(|| Options.get("size"))
			.and_then(Value::as_u64)
			.unwrap_or(20);

		let Offset =
			Options.get("offset").and_then(Value::as_u64).unwrap_or(0);

		let SortBy = Options.get("sortBy").map(Text_Of).unwrap_or_default();

		let SortOrder =
			Options.get("sortOrder").map(Sort_Order_Text).unwrap_or_default();

		let Category = Options
			.get("category")
			.and_then(Value::as_str)
			.unwrap_or("")
			.to_string();

		let TargetPlatform = Options
			.get("targetPlatform")
			.and_then(Value::as_str)
			.unwrap_or("")
			.to_string();

		return (
			Query,
			Size,
			Offset,
			SortBy,
			SortOrder,
			Category,
			TargetPlatform,
		);
	}

	let Query = Arguments.first().map(Text_Of).unwrap_or_default();

	let Size = Arguments.get(1).and_then(Value::as_u64).unwrap_or(20);

	let Offset = Arguments.get(2).and_then(Value::as_u64).unwrap_or(0);

	let (SortBy, SortOrder, Category, TargetPlatform) =
		match Arguments.get(3) {
			Some(Value::Object(Options)) => (
				Options.get("sortBy").map(Text_Of).unwrap_or_default(),
				Options
					.get("sortOrder")
					.map(Sort_Order_Text)
					.unwrap_or_default(),
				Options
					.get("category")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string(),
				Options
					.get("targetPlatform")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string(),
			),

			Some(Each) => (
				Text_Of(Each),
				Arguments
					.get(4)
					.map(Sort_Order_Text)
					.unwrap_or_default(),
				Arguments
					.get(5)
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string(),
				Arguments
					.get(6)
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string(),
			),

			None => (
				String::new(),
				String::new(),
				String::new(),
				String::new(),
			),
		};

	// A positional caller may omit the category slot and pass the platform
	// directly after `sortOrder`.
	let (Category, TargetPlatform) = match Arguments.get(6).is_none()
		&& Looks_Like_Platform(&Category)
	{
		true => (String::new(), Category),

		false => (Category, TargetPlatform),
	};

	(Query, Size, Offset, SortBy, SortOrder, Category, TargetPlatform)
}

/// `getManifest`: the static product gallery object, a local VSIX manifest or
/// a gallery extension's manifest read from its downloaded VSIX.
async fn Manifest(Arguments:&[Value]) -> Result<Value, String> {
	// A local VSIX path (bare string or path object) delegates to the
	// extension manifest reader before identifier parsing, because every
	// bare string also parses as an identifier.
	if let Some(First) = Arguments.first() {
		if let Ok(Path) =
			crate::IPC::WindServiceHandlers::Utilities::PathExtraction::Fn(First)
		{
			if Path.to_lowercase().ends_with(".vsix")
				|| std::path::Path::new(&Path).is_file()
			{
				return crate::IPC::WindServiceHandlers::Extension::ExtensionGetManifest::Fn(
					Arguments.to_vec(),
				)
				.await;
			}
		}
	}

	// A bare string without a `publisher.name` dot names a manifest source
	// rather than an extension id (for example the gallery itself), so it
	// falls through to the static product gallery object.
	let Identifier = Arguments
		.first()
		.and_then(Identifier_From_Value)
		.filter(|Identifier| match Arguments.first() {
			Some(Value::String(_)) => Identifier.contains('.'),

			_ => true,
		});

	let Some(Identifier) = Identifier else {
		return Product_Gallery().ok_or_else(|| {
			String::from(
				"extensionGallery:getManifest: product.json has no \
				 extensionsGallery object",
			)
		});
	};

	let Version = Version_From_Args(Arguments);

	let TargetPlatform = Target_Platform_From_Args(Arguments);

	let Options = Gallery::Query_Options::From_Args(Arguments);

	let URI = Gallery::Download_With_Options(
		&Identifier,
		&Version,
		&TargetPlatform,
		&Options,
	)
	.await?;

	let Path =
		crate::IPC::WindServiceHandlers::Utilities::PathExtraction::Fn(&URI)
			.map_err(|Error| {
				format!("extensionGallery:getManifest: VSIX path: {Error}")
			})?;

	crate::ExtensionManagement::VSIXInstaller::ReadFullManifest(
		std::path::Path::new(&Path),
	)
	.map_err(|Error| format!("extensionGallery:getManifest: {Error}"))
}

/// `getExtensions`/`query`: registry rows for the named identifiers.
async fn Extensions(Arguments:&[Value]) -> Result<Value, String> {
	let Identifiers = Identifiers_From_Args(Arguments);

	if Identifiers.is_empty() {
		return Ok(Value::Array(Vec::new()));
	}

	let TargetPlatform = Target_Platform_From_Args(Arguments);

	let Options = Gallery::Query_Options::From_Args(Arguments);

	let Outcome = match Identifiers.len() > 1 {
		true => {
			Gallery::Query_Latest_Options(
				&Identifiers,
				&TargetPlatform,
				&Options,
			)
			.await
		},

		false => {
			Gallery::Query_With_Options(
				&Identifiers,
				"",
				&TargetPlatform,
				&Options,
			)
			.await
		},
	};

	Outcome.map(Value::Array)
}

/// `search`: gallery search with the workbench's positional/options shape.
async fn Search(Arguments:&[Value]) -> Result<Value, String> {
	let (Query, Size, Offset, SortBy, SortOrder, Category, TargetPlatform) =
		Search_Params(Arguments);

	let Options = Gallery::Query_Options::From_Args(Arguments);

	Gallery::Search_With_Options(
		&Query,
		Offset,
		Size,
		&SortBy,
		&SortOrder,
		&Category,
		&TargetPlatform,
		&Options,
	)
	.await
}

/// `download`: fetch the extension's VSIX and answer its `file://` URI.
async fn Download(Arguments:&[Value]) -> Result<Value, String> {
	let Identifier = Arguments
		.first()
		.and_then(Identifier_From_Value)
		.unwrap_or_default();

	if Identifier.is_empty() {
		return Err(String::from(
			"extensionGallery:download requires an extension identifier",
		));
	}

	let Version = Version_From_Args(Arguments);

	let TargetPlatform = Target_Platform_From_Args(Arguments);

	let Options = Gallery::Query_Options::From_Args(Arguments);

	Gallery::Download_With_Options(
		&Identifier,
		&Version,
		&TargetPlatform,
		&Options,
	)
	.await
}

/// Dispatches one `extensionGallery:*` / `extensionsGallery:*` command, or
/// `None` when unknown.
pub(crate) async fn Route(
	Command:&str,

	Arguments:&[Value],
) -> Option<Result<Value, String>> {
	match Subcommand(Command) {
		"getManifest" => Some(Manifest(Arguments).await),

		"getExtensions" | "query" => Some(Extensions(Arguments).await),

		"search" => Some(Search(Arguments).await),

		"download" => Some(Download(Arguments).await),

		"getTargetPlatform" => {
			Some(Ok(json!(Gallery::Current_TargetPlatform())))
		},

		"getExtensionsControlManifest" => {
			Some(Ok(Gallery::ControlManifest()))
		},

		"getGalleryManifest" => Some(Product_Gallery().ok_or_else(|| {
			String::from(
				"extensionGallery:getGalleryManifest: product.json has no \
				 extensionsGallery object",
			)
		})),

		"getReadme" => Some(Asset_Text(Arguments, "getReadme", "README.md").await),

		"getChangelog" => {
			Some(Asset_Text(Arguments, "getChangelog", "CHANGELOG.md").await)
		},

		"getAsset" => Some(Asset_Get(Arguments).await),

		"getAssetUri" => Some(Asset_Uri(Arguments)),

		"reportStatistic" | "reportStatistics" => Some(Ok(Value::Null)),

		"getStatistics" => Some(Err(String::from(
			"extensionGallery:getStatistics: statistics are not exposed by \
			 the Open VSX gallery; reportStatistic is a best-effort no-op \
			 (aligned with the Rest gallery substitute)",
		))),

		_ => None,
	}
}

#[cfg(test)]
mod Test {
	use super::Route;

	/// The gallery dispatcher answers the target platform and control manifest
	/// under both prefixes, refuses unknown commands, and names the missing
	/// product gallery when `getManifest` has no configuration.
	#[tokio::test]
	async fn gallery_route_answers_platform_and_control_manifest() {
		let Platform = Route("extensionGallery:getTargetPlatform", &[])
			.await
			.expect("known command")
			.expect("target platform");

		assert!(
			Platform.as_str().is_some_and(|Text| !Text.is_empty()),
			"{Platform}"
		);

		let Control =
			Route("extensionsGallery:getExtensionsControlManifest", &[])
				.await
				.expect("known command")
				.expect("control manifest");

		assert!(Control.is_object(), "{Control}");

		assert!(Route("extensionGallery:unknown", &[]).await.is_none());

		let Error = Route("extensionGallery:getManifest", &[])
			.await
			.expect("known command")
			.expect_err("no product gallery");

		assert!(
			Error.contains("product.json has no extensionsGallery object"),
			"{Error}"
		);
	}
}
