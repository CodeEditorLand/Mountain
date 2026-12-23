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
//! - `Search_With_Options(..., <Options>)`, `Query_With_Options(<IDs>,
//!   <Version>, <TargetPlatform>, <Options>)`, `Query_Latest_Options` and
//!   `Download_With_Options`: the same calls with `Query_Options`
//!   (`ProductVersion`, `IncludePreRelease`, `Compatible`). When
//!   `IncludePreRelease` is false, pre-release rows are dropped before the
//!   newest version is chosen; when `Compatible` and `ProductVersion` are set,
//!   `engines.vscode` is evaluated with `Is_Engine_Compatible` and an
//!   incompatible primary version falls back to the newest compatible version
//!   named by `allVersions`. `Query_Options::From_Args` reads the options from
//!   argument objects (`productVersion`, `preRelease`/`includePreRelease`,
//!   `compatible`, including an extension envelope's `properties`).
//! - `Is_Engine_Compatible(<Engines>, <ProductVersion>) -> bool` /
//!   `Engine_Range_Allows(<Range>, <ProductVersion>) -> bool`: semver range
//!   check mirroring VS Code's `isEngineValid` (`*`, caret, `>=`, wildcards,
//!   specificity and the `<1.0.0` rule). `Is_Engine_Compatible_At` and
//!   `Engine_Range_Allows_At` add the product-date `notBefore` check for an
//!   engine range carrying a `-YYYYMMDD[HH[MM]]` pre-release suffix; the
//!   option-less forms skip that check.
//! - `Is_PreRelease(<Version>) -> bool`: whether a version string carries a
//!   semver pre-release suffix.
//! - `Query(<IDs>) -> Result<Vec<Value>, String>` / `Query_With(<IDs>,
//!   <Version>, <TargetPlatform>)`: fetches one registry entry per
//!   `publisher.name` identifier, skipping unknown or malformed ids. Each row
//!   lists every version the registry's `allVersions` map names and its
//!   primary version carries the host/requested platform download.
//!   `Query_Latest(<IDs>, <TargetPlatform>)` returns only the primary version
//!   per row for multi-id lookups that read `versions[0]`.
//! - Every `versions` row carries the row's VSIX package file plus, when the
//!   registry names them, a `Microsoft.VisualStudio.Services.VsixSignature`
//!   asset (`files.signature` or `files["Microsoft.VisualStudio.Services.
//!   VsixSignature"]` or top-level `signature`) and one
//!   `Microsoft.VisualStudio.Code.Translation.<LOCALE>` asset per
//!   `files.translations` / `files["Microsoft.VisualStudio.Code.Translation.
//!   <LOCALE>"]` entry. The workbench substitute derives `isSigned` and
//!   `assets.coreTranslations` from these files.
//! - `Download(<Identifier>, <Version>) -> Result<Value, String>` /
//!   `Download_With(<Identifier>, <Version>, <TargetPlatform>)`: fetches
//!   metadata, selects the platform-specific asset from the registry's
//!   `downloads` map (falling back to the universal `files.download`), writes
//!   the VSIX atomically under `<FiddeeRoot>/cache/extensions/` and returns a
//!   `file://` URI component.
//! - A published SHA-256 digest (`sha256`/`checksum`/`hash` at the top level,
//!   under `files`, or under `properties`) is verified against the downloaded
//!   bytes before the cache file is written; a mismatch fails the download.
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
//! - `Download` verifies a published SHA-256 digest when the metadata carries
//!   one, but never verifies a VSIX signature (no CMS/PKCS#7 verifier exists
//!   in this crate's dependencies); the signature asset URL propagated on
//!   version rows is only the registry's published location. The write is staged through a sibling
//!   temporary file so a failed fetch, checksum or write leaves the previous
//!   cache file intact, but a crash between write and rename can leave the
//!   temp file and a rename failure after the replace fallback can leave no
//!   cache file.
//! - Readme/changelog text is not fetched here: the workbench's substitute
//!   gallery fetches it through `extensionsGallery.resourceUrlTemplate`.
//! - Versions other than the primary one in `versions` carry their own
//!   `targetPlatform`/download URL when the registry's `allVersions` rows
//!   include them, otherwise `universal` with no download URL.
//! - Search rows carry only the latest version's platform variants; `Query`
//!   rows list every version from the registry's `allVersions` map.
//! - `TargetPlatform` defaults to the host platform when omitted, so a
//!   platform-specific extension gets its matching build without the caller
//!   naming the platform.
//! - `Query_Options` defaults to `IncludePreRelease = true` and
//!   `Compatible = false` so callers that do not pass options keep the legacy
//!   latest-version behaviour. Rest's gallery substitute forwards
//!   `productVersion`, `preRelease`/`includePreRelease`, `compatible` and
//!   (single-id) `version` for the filters to take effect end to end.

use std::{
	cmp::Ordering,
	path::PathBuf,
	sync::{
		OnceLock,
		atomic::{AtomicU64, Ordering as AtomicOrdering},
	},
	time::{SystemTime, UNIX_EPOCH},
};

use serde_json::{Map, Value, json};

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

/// Whether a version string carries a semver pre-release suffix
/// (`1.2.3-beta.1`); build metadata (`+build`) does not count.
pub fn Is_PreRelease(Version:&str) -> bool {
	let Core = Version.split('+').next().unwrap_or(Version);

	Core.split_once('-').is_some()
}

/// One parsed `engines.vscode` range (the subset VS Code's validator accepts:
/// `*`, `^x.y.z`, `>=x.y.z`, `x.y.z` with `x` wildcards).
struct Version_Range {
	/// Whether the range is caret-scoped.
	Caret:bool,

	/// Whether the range is a `>=` minimum.
	Minimum:bool,

	/// Major base.
	Major:u64,

	/// Whether the major must match exactly.
	MajorEqual:bool,

	/// Minor base.
	Minor:u64,

	/// Whether the minor must match exactly.
	MinorEqual:bool,

	/// Patch base.
	Patch:u64,

	/// Whether the patch must match exactly.
	PatchEqual:bool,

	/// Product-date lower bound (`-YYYYMMDD[HH[MM]]` suffix) as
	/// `(year, month, day, hour, minute)`, when the range carries one.
	NotBefore:Option<(u16, u8, u8, u8, u8)>,
}

/// Parses one `engines.vscode` range; `None` for a malformed range.
fn Parse_Range(Text:&str) -> Option<Version_Range> {
	let Trimmed = Text.trim();

	if Trimmed == "*" {
		return Some(Version_Range {
			Caret:false,
			Minimum:false,
			Major:0,
			MajorEqual:false,
			Minor:0,
			MinorEqual:false,
			NotBefore:None,
			Patch:0,
			PatchEqual:false,
		});
	}

	let (Caret, Minimum, Rest) =
		if let Some(Rest) = Trimmed.strip_prefix('^') {
			(true, false, Rest)
		} else if let Some(Rest) = Trimmed.strip_prefix(">=") {
			(false, true, Rest)
		} else {
			(false, false, Trimmed)
		};

	let Core = Rest.split(['-', '+']).next().unwrap_or(Rest);

	let NotBefore = Rest
		.split_once('-')
		.and_then(|(_, Suffix)| Parse_NotBefore(Suffix));

	let Parts:Vec<&str> = Core.split('.').collect();

	if Parts.len() < 2 || Parts.len() > 3 {
		return None;
	}

	let mut Values = [(0u64, false); 3];

	for (Index, Part) in Parts.iter().enumerate() {
		if Part.eq_ignore_ascii_case("x") || *Part == "*" {
			Values[Index] = (0, false);
		} else {
			let Number = Part.parse::<u64>().ok()?;

			Values[Index] = (Number, true);
		}
	}

	Some(Version_Range {
		Caret,
		Minimum,
		Major:Values[0].0,
		MajorEqual:Values[0].1,
		Minor:Values[1].0,
		MinorEqual:Values[1].1,
		NotBefore,
		Patch:Values[2].0,
		PatchEqual:Values[2].1,
	})
}

/// Parses a `-YYYYMMDD[HH[MM]]` engine pre-release suffix into
/// `(year, month, day, hour, minute)`; `None` for any other suffix.
fn Parse_NotBefore(Suffix:&str) -> Option<(u16, u8, u8, u8, u8)> {
	let Digits = Suffix.trim();

	if !Digits.chars().all(|Character| Character.is_ascii_digit()) {
		return None;
	}

	if !matches!(Digits.len(), 8 | 10 | 12) {
		return None;
	}

	let Year = Digits.get(0..4)?.parse::<u16>().ok()?;
	let Month = Digits.get(4..6)?.parse::<u8>().ok()?;
	let Day = Digits.get(6..8)?.parse::<u8>().ok()?;
	let Hour = Digits
		.get(8..10)
		.and_then(|Text| Text.parse::<u8>().ok())
		.unwrap_or(0);
	let Minute = Digits
		.get(10..12)
		.and_then(|Text| Text.parse::<u8>().ok())
		.unwrap_or(0);

	Some((Year, Month, Day, Hour, Minute))
}

/// Parses a product date (`2024-01-01T12:30:00Z`, `2024-01-01 12:30`,
/// `2024-01-01` or compact `YYYYMMDD[HHMM]`) into the same comparison tuple as
/// `Parse_NotBefore`.
fn Parse_ProductDate(Text:&str) -> Option<(u16, u8, u8, u8, u8)> {
	let Digits:String = Text
		.chars()
		.filter(|Character| Character.is_ascii_digit())
		.collect();

	if Digits.len() < 8 {
		return None;
	}

	let Year = Digits.get(0..4)?.parse::<u16>().ok()?;
	let Month = Digits.get(4..6)?.parse::<u8>().ok()?;
	let Day = Digits.get(6..8)?.parse::<u8>().ok()?;
	let Hour = Digits
		.get(8..10)
		.and_then(|Part| Part.parse::<u8>().ok())
		.unwrap_or(0);
	let Minute = Digits
		.get(10..12)
		.and_then(|Part| Part.parse::<u8>().ok())
		.unwrap_or(0);

	Some((Year, Month, Day, Hour, Minute))
}

/// Parses the numeric `major.minor.patch` core of one version string.
fn Parse_Version_Core(Version:&str) -> Option<(u64, u64, u64)> {
	let Core = Version.trim().split(['-', '+']).next()?;

	let mut Parts = Core.split('.');

	let Major = Parts.next()?.parse::<u64>().ok()?;

	let Minor = Parts.next().unwrap_or("0").parse::<u64>().ok()?;

	let Patch = Parts.next().unwrap_or("0").parse::<u64>().ok()?;

	Some((Major, Minor, Patch))
}

/// Whether an `engines.vscode` range accepts `ProductVersion`, mirroring VS
/// Code's `isEngineValid` range semantics (caret, `>=`, wildcards, specificity
/// and the `<1.0.0` compatibility rule). No product date is supplied, so a
/// range's `notBefore` suffix is not enforced.
pub fn Engine_Range_Allows(Range:&str, ProductVersion:&str) -> bool {
	Engine_Range_Allows_At(Range, ProductVersion, None)
}

/// `Engine_Range_Allows` with a product date for the `notBefore` suffix check.
pub fn Engine_Range_Allows_At(
	Range:&str,
	ProductVersion:&str,
	ProductDate:Option<&str>,
) -> bool {
	let Range = Range.trim();

	if Range == "*" {
		return true;
	}

	let Parsed = match Parse_Range(Range) {
		Some(Parsed) => Parsed,

		None => return false,
	};

	let (Current_Major, Current_Minor, Current_Patch) =
		match Parse_Version_Core(ProductVersion) {
			Some(Version) => Version,

			None => return false,
		};

	let ProductParts = ProductDate.and_then(Parse_ProductDate);

	// VS Code requires a specific major (and minor for 0.x) in the range.
	if Parsed.Major == 0 {
		if !Parsed.MajorEqual || !Parsed.MinorEqual {
			return false;
		}
	} else if !Parsed.MajorEqual {
		return false;
	}

	let mut MajorBase = Parsed.Major;

	let mut MinorBase = Parsed.Minor;

	let mut PatchBase = Parsed.Patch;

	let mut MajorEqual = Parsed.MajorEqual;

	let mut MinorEqual = Parsed.MinorEqual;

	let mut PatchEqual = Parsed.PatchEqual;

	if Parsed.Caret {
		if MajorBase == 0 {
			PatchEqual = false;
		} else {
			MinorEqual = false;
			PatchEqual = false;
		}
	}

	if Parsed.Minimum {
		if Current_Major > MajorBase {
			return true;
		}

		if Current_Major < MajorBase {
			return false;
		}

		if Current_Minor > MinorBase {
			return true;
		}

		if Current_Minor < MinorBase {
			return false;
		}

		if Current_Patch < PatchBase {
			return false;
		}

		if let (Some(Parts), Some(NotBefore)) = (ProductParts, Parsed.NotBefore)
		{
			if Parts < NotBefore {
				return false;
			}
		}

		return true;
	}

	// Anything < 1.0.0 is compatible with >= 1.0.0, except exact matches.
	if Current_Major == 1
		&& MajorBase == 0
		&& (!MajorEqual || !MinorEqual || !PatchEqual)
	{
		MajorBase = 1;
		MinorBase = 0;
		PatchBase = 0;
		MajorEqual = true;
		MinorEqual = false;
		PatchEqual = false;
	}

	if Current_Major < MajorBase {
		return false;
	}

	if Current_Major > MajorBase {
		return !MajorEqual;
	}

	if Current_Minor < MinorBase {
		return false;
	}

	if Current_Minor > MinorBase {
		return !MinorEqual;
	}

	if Current_Patch < PatchBase {
		return false;
	}

	if Current_Patch > PatchBase {
		return !PatchEqual;
	}

	if let (Some(Parts), Some(NotBefore)) = (ProductParts, Parsed.NotBefore) {
		if Parts < NotBefore {
			return false;
		}
	}

	true
}

/// Whether a manifest's `engines` object accepts `ProductVersion`. An empty
/// product version or a missing `engines.vscode` is treated as compatible so
/// callers that do not know the product version never drop entries.
pub fn Is_Engine_Compatible(Engines:&Value, ProductVersion:&str) -> bool {
	Is_Engine_Compatible_At(Engines, ProductVersion, None)
}

/// `Is_Engine_Compatible` with a product date for `notBefore` engine suffixes.
pub fn Is_Engine_Compatible_At(
	Engines:&Value,
	ProductVersion:&str,
	ProductDate:Option<&str>,
) -> bool {
	let Product = ProductVersion.trim();

	if Product.is_empty() {
		return true;
	}

	let Range = Engines
		.get("vscode")
		.and_then(Value::as_str)
		.or_else(|| Engines.as_str())
		.map(str::trim)
		.unwrap_or("*");

	if Range.is_empty() {
		return true;
	}

	Engine_Range_Allows_At(Range, Product, ProductDate)
}

/// Version-selection options for gallery search, query and download.
#[derive(Clone, Debug)]
pub struct Query_Options {
	/// Product version used to evaluate `engines.vscode` when `Compatible` is
	/// set (for example `"1.96.0"`).
	pub ProductVersion:String,

	/// Product build date (`2024-01-01T00:00:00Z`) for engine ranges carrying
	/// a `notBefore` suffix; `None` skips the date check.
	pub ProductDate:Option<String>,

	/// Whether pre-release versions may be selected. Defaults to `true` so
	/// callers that do not pass options keep the legacy latest-version
	/// behaviour.
	pub IncludePreRelease:bool,

	/// Whether `engines.vscode` must accept `ProductVersion`.
	pub Compatible:bool,
}

impl Default for Query_Options {
	fn default() -> Self {
		Self {
			ProductDate:None,

			ProductVersion:String::new(),
			IncludePreRelease:true,
			Compatible:false,
		}
	}
}

impl Query_Options {
	/// Whether `engines.vscode` filtering is active.
	fn Filters_Compatibility(&self) -> bool {
		self.Compatible && !self.ProductVersion.trim().is_empty()
	}

	/// Whether pre-release versions are excluded.
	fn Filters_PreRelease(&self) -> bool {
		!self.IncludePreRelease
	}

	/// Whether any version filter is active.
	fn Active(&self) -> bool {
		self.Filters_Compatibility() || self.Filters_PreRelease()
	}

	/// Reads `productVersion`, `preRelease`/`includePreRelease` and `compatible`
	/// from one options object (or an extension envelope's `properties`).
	pub fn From_Object(
		Object:&Map<String, Value>,
		Defaults:&Self,
	) -> Self {
		let mut Out = Defaults.clone();

		let Properties = Object.get("properties").and_then(Value::as_object);

		let Product = Object
			.get("productVersion")
			.or_else(|| {
				Properties.and_then(|Properties| Properties.get("productVersion"))
			});

		if let Some(Product) = Product {
			let Version = match Product {
				Value::String(Text) => Text.trim().to_string(),

				Value::Object(Fields) => Fields
					.get("version")
					.and_then(Value::as_str)
					.unwrap_or("")
					.trim()
					.to_string(),

				_ => String::new(),
			};

			if !Version.is_empty() {
				Out.ProductVersion = Version;
			}

			if let Value::Object(Fields) = Product {
				if let Some(Date) =
					Fields.get("date").and_then(Value::as_str)
				{
					let Date = Date.trim();

					if !Date.is_empty() {
						Out.ProductDate = Some(Date.to_string());
					}
				}
			}
		}

		if let Some(Compatible) = Object.get("compatible").and_then(Value::as_bool)
		{
			Out.Compatible = Compatible;
		}

		let PreRelease = Object
			.get("preRelease")
			.and_then(Value::as_bool)
			.or_else(|| {
				Object
					.get("isPreReleaseVersion")
					.and_then(Value::as_bool)
			})
			.or_else(|| {
				Object
					.get("includePreRelease")
					.and_then(Value::as_bool)
			})
			.or_else(|| {
				Properties
					.and_then(|Properties| Properties.get("preRelease"))
					.and_then(Value::as_bool)
			})
			.or_else(|| {
				Properties
					.and_then(|Properties| {
						Properties.get("isPreReleaseVersion")
					})
					.and_then(Value::as_bool)
			})
			.or_else(|| {
				Properties
					.and_then(|Properties| {
						Properties.get("includePreRelease")
					})
					.and_then(Value::as_bool)
			});

		if let Some(PreRelease) = PreRelease {
			Out.IncludePreRelease = PreRelease;
		}

		Out
	}

	/// Reads the options from every object argument in order, later objects
	/// overriding earlier ones.
	pub fn From_Args(Arguments:&[Value]) -> Self {
		let mut Out = Self::default();

		for Each in Arguments {
			if let Value::Object(Object) = Each {
				Out = Self::From_Object(Object, &Out);
			}
		}

		Out
	}
}

/// One candidate version extracted from a registry entry.
#[derive(Clone)]
struct Version_Candidate {
	/// Version string.
	Version:String,

	/// Target platform (`universal` when unknown).
	TargetPlatform:String,

	/// Download URL when the candidate carries one.
	Download:String,

	/// `engines` object when the candidate carries one.
	Engines:Option<Value>,

	/// Whether the candidate is a pre-release.
	PreRelease:bool,

	/// Signature asset URL when the candidate carries one.
	Signature:String,

	/// `(locale, url)` core-translation assets the candidate carries.
	Translations:Vec<(String, String)>,
}

/// The signature URL and core-translation `(locale, url)` assets of one raw
/// registry row's `files` map (or top-level `signature`).
fn Version_Assets(Row:&Value) -> (String, Vec<(String, String)>) {
	let mut Signature = String::new();

	let mut Translations:Vec<(String, String)> = Vec::new();

	let Url_Of = |Each:&Value| {
		Each.as_str()
			.map(str::to_string)
			.or_else(|| {
				Each.get("source").and_then(Value::as_str).map(str::to_string)
			})
	};

	if let Some(Files) = Row.get("files").and_then(Value::as_object) {
		for (Key, Each) in Files {
			let Some(Url) = Url_Of(Each) else {
				continue;
			};

			if Url.is_empty() {
				continue;
			}

			if Key == "signature"
				|| Key == "Microsoft.VisualStudio.Services.VsixSignature"
			{
				Signature = Url;
			} else if let Some(Locale) = Key
				.strip_prefix("Microsoft.VisualStudio.Code.Translation.")
			{
				Translations.push((Locale.to_uppercase(), Url));
			}
		}

		if let Some(Value::Object(Map)) = Files.get("translations") {
			for (Locale, Each) in Map {
				if let Some(Url) = Url_Of(Each) {
					if !Url.is_empty() {
						Translations.push((Locale.to_uppercase(), Url));
					}
				}
			}
		}
	}

	if Signature.is_empty() {
		if let Some(Url) = Row.get("signature").and_then(Value::as_str) {
			if !Url.is_empty() {
				Signature = Url.to_string();
			}
		}
	}

	(Signature, Translations)
}

/// Adds one version row to `Out` when its version string is safe.
fn Push_Candidate(Out:&mut Vec<Version_Candidate>, Version:&str, Row:&Value) {
	if Version.is_empty() || !Is_Safe_Segment(Version) {
		return;
	}

	let TargetPlatform = Row
		.get("targetPlatform")
		.and_then(Value::as_str)
		.filter(|Each| !Each.is_empty())
		.unwrap_or("universal")
		.to_string();

	let Download = Row
		.get("files")
		.and_then(|Files| Files.get("download"))
		.and_then(Value::as_str)
		.or_else(|| Row.get("download").and_then(Value::as_str))
		.unwrap_or("")
		.to_string();

	let Engines = Row
		.get("engines")
		.cloned()
		.or_else(|| {
			Row.get("properties")
				.and_then(|Properties| Properties.get("engines"))
				.cloned()
		});

	let PreRelease = Row
		.get("preRelease")
		.and_then(Value::as_bool)
		.or_else(|| {
			Row.get("isPreReleaseVersion")
				.and_then(Value::as_bool)
		})
		.unwrap_or_else(|| Is_PreRelease(Version));

	let (Signature, Translations) = Version_Assets(Row);

	Out.push(Version_Candidate {
		Version:Version.to_string(),
		TargetPlatform,
		Download,
		Engines,
		PreRelease,
		Signature,
		Translations,
	});
}

/// Every version candidate named by an entry's `allVersions` (object map or
/// array), falling back to the entry's own `version`.
fn Version_Candidates(Entry:&Value) -> Vec<Version_Candidate> {
	let mut Out:Vec<Version_Candidate> = Vec::new();

	match Entry.get("allVersions") {
		Some(Value::Object(All)) => {
			for (Key, Row) in All {
				if Key == "latest" || Key == "pre-release" {
					continue;
				}

				match Row {
					Value::Object(_) => {
						let Version = Row
							.get("version")
							.and_then(Value::as_str)
							.unwrap_or(Key.as_str());

						Push_Candidate(&mut Out, Version, Row);
					},

					Value::Array(Rows) => {
						for Each in Rows {
							let Version = Each
								.get("version")
								.and_then(Value::as_str)
								.unwrap_or(Key.as_str());

							Push_Candidate(&mut Out, Version, Each);
						}
					},

					// Open VSX may map a version to its timestamp string (or
					// another scalar); the key is still the version.
					_ => {
						Push_Candidate(
							&mut Out,
							Key.as_str(),
							&Value::Null,
						);
					},
				}
			}
		},

		Some(Value::Array(All)) => {
			for Row in All {
				if let Some(Version) =
					Row.get("version").and_then(Value::as_str)
				{
					Push_Candidate(&mut Out, Version, Row);
				}
			}
		},

		_ => {},
	}

	if Out.is_empty() {
		if let Some(Version) = Entry.get("version").and_then(Value::as_str) {
			Push_Candidate(&mut Out, Version, Entry);
		}
	}

	Out
}

/// The candidate for an entry's primary `version`.
fn Primary_Candidate(Entry:&Value) -> Option<Version_Candidate> {
	let Version = Entry.get("version").and_then(Value::as_str)?;

	if Version.is_empty() || !Is_Safe_Segment(Version) {
		return None;
	}

	let TargetPlatform = Entry
		.get("targetPlatform")
		.and_then(Value::as_str)
		.filter(|Each| !Each.is_empty())
		.unwrap_or("universal")
		.to_string();

	let Download = Entry
		.get("files")
		.and_then(|Files| Files.get("download"))
		.and_then(Value::as_str)
		.unwrap_or("")
		.to_string();

	let Engines = Entry
		.get("engines")
		.cloned()
		.or_else(|| {
			Entry
				.get("properties")
				.and_then(|Properties| Properties.get("engines"))
				.cloned()
		})
		.or_else(|| {
			Version_Candidates(Entry)
				.into_iter()
				.find(|Each| Each.Version == Version)
				.and_then(|Each| Each.Engines)
		});

	let PreRelease = Entry
		.get("preRelease")
		.and_then(Value::as_bool)
		.or_else(|| {
			Entry
				.get("isPreReleaseVersion")
				.and_then(Value::as_bool)
		})
		.unwrap_or_else(|| Is_PreRelease(Version));

	let (Signature, Translations) = Version_Assets(Entry);

	Some(Version_Candidate {
		Version:Version.to_string(),
		TargetPlatform,
		Download,
		Engines,
		PreRelease,
		Signature,
		Translations,
	})
}

/// Whether a candidate survives the options' pre-release and engine filters.
fn Candidate_Accepted(
	Candidate:&Version_Candidate,
	Options:&Query_Options,
) -> bool {
	if Options.Filters_PreRelease() && Candidate.PreRelease {
		return false;
	}

	if Options.Filters_Compatibility() {
		if let Some(Engines) = &Candidate.Engines {
			if !Is_Engine_Compatible_At(
				Engines,
				&Options.ProductVersion,
				Options.ProductDate.as_deref(),
			) {
				return false;
			}
		}
	}

	true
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

/// The `engines.vscode` string of an optional engines object.
fn Engine_String(Engines:&Option<Value>) -> String {
	Engines
		.as_ref()
		.and_then(|Each| Each.get("vscode"))
		.and_then(Value::as_str)
		.or_else(|| Engines.as_ref().and_then(Value::as_str))
		.unwrap_or("")
		.to_string()
}

/// One row of the gallery `versions` array.
fn Version_Row(
	Version:&str,
	TargetPlatform:&str,
	Download:&str,
	Engine:&str,
	Signature:&str,
	Translations:&[(String, String)],
) -> Value {
	let mut Files:Vec<Value> = Vec::new();

	if !Download.is_empty() {
		Files.push(json!({
			"assetType": "Microsoft.VisualStudio.Services.VSIXPackage",
			"source": Download,
		}));
	}

	if !Signature.is_empty() {
		Files.push(json!({
			"assetType": "Microsoft.VisualStudio.Services.VsixSignature",
			"source": Signature,
		}));
	}

	for (Locale, Url) in Translations {
		Files.push(json!({
			"assetType": format!("Microsoft.VisualStudio.Code.Translation.{Locale}"),
			"source": Url,
		}));
	}

	json!({
		"assetUri": Download,
		"engine": Engine,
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
/// own version. Only the newest accepted version's platform rows are
/// materialised; a popular extension can have hundreds of versions and
/// thousands of platform rows. The pre-release and `engines.vscode` filters
/// are applied before picking the newest version.
fn Search_Versions(
	Entry:&Value,
	Preferred:&str,
	Options:&Query_Options,
) -> Vec<Value> {
	let Candidates:Vec<Version_Candidate> = Version_Candidates(Entry)
		.into_iter()
		.filter(|Each| Candidate_Accepted(Each, Options))
		.collect();

	let mut Latest = String::new();

	for Each in &Candidates {
		if Latest.is_empty()
			|| Compare_Version(&Each.Version, &Latest) == Ordering::Greater
		{
			Latest = Each.Version.clone();
		}
	}

	let mut Rows:Vec<Value> = Vec::new();

	if !Latest.is_empty() {
		for Each in &Candidates {
			if Each.Version == Latest {
				Rows.push(Version_Row(
					&Each.Version,
					&Each.TargetPlatform,
					&Each.Download,
					&Engine_String(&Each.Engines),
					&Each.Signature,
					&Each.Translations,
				));
			}
		}
	}

	Sort_Versions(&mut Rows, Preferred);

	Rows
}

/// The `versions` array of a detail entry: the primary version (with the
/// selected platform download) first, then every other version named by
/// `allVersions` with its own platform and download URL when the registry
/// provides them. Pre-release and `engines.vscode` filters apply to both the
/// primary row and the historical rows.
fn Detail_Versions(
	Meta:&Value,
	Preferred:&str,
	Download:&str,
	Platform:&str,
	Include_All:bool,
	Options:&Query_Options,
) -> Vec<Value> {
	let Primary = Meta.get("version").and_then(Value::as_str).unwrap_or("");

	let mut Rows:Vec<Value> = Vec::new();

	let Primary_Candidate_Value = Primary_Candidate(Meta);

	let Primary_Accepted = Primary_Candidate_Value
		.as_ref()
		.map(|Each| Candidate_Accepted(Each, Options))
		.unwrap_or(true);

	let Primary_Engine = Primary_Candidate_Value
		.as_ref()
		.map(|Each| Engine_String(&Each.Engines))
		.unwrap_or_default();

	let (Primary_Signature, Primary_Translations) = match &Primary_Candidate_Value
	{
		Some(Each) => (Each.Signature.clone(), Each.Translations.clone()),

		None => Version_Assets(Meta),
	};

	if !Primary.is_empty() && Is_Safe_Segment(Primary) && Primary_Accepted {
		Rows.push(Version_Row(
			Primary,
			Platform,
			Download,
			&Primary_Engine,
			&Primary_Signature,
			&Primary_Translations,
		));
	}

	if Include_All {
		for Candidate in Version_Candidates(Meta) {
			if Candidate.Version == Primary
				|| !Candidate_Accepted(&Candidate, Options)
			{
				continue;
			}

			Rows.push(Version_Row(
				&Candidate.Version,
				&Candidate.TargetPlatform,
				&Candidate.Download,
				&Engine_String(&Candidate.Engines),
				&Candidate.Signature,
				&Candidate.Translations,
			));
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

	let Engine = Entry
		.get("engines")
		.and_then(|Engines| Engines.get("vscode"))
		.and_then(Value::as_str)
		.unwrap_or("");

	json!({
		"categories": Categories,
		"description": Description,
		"displayName": Display,
		"engine": Engine,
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
fn To_Extension(
	Entry:&Value,
	Preferred:&str,
	Options:&Query_Options,
) -> Option<Value> {
	let Namespace = Entry.get("namespace")?.as_str()?;

	let Name = Entry.get("name")?.as_str()?;

	if !Is_Safe_Segment(Namespace) || !Is_Safe_Segment(Name) {
		return None;
	}

	let Versions = Search_Versions(Entry, Preferred, Options);

	if Options.Active() && Versions.is_empty() {
		return None;
	}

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
	Options:&Query_Options,
) -> Option<Value> {
	let Namespace = Meta.get("namespace")?.as_str()?;

	let Name = Meta.get("name")?.as_str()?;

	if !Is_Safe_Segment(Namespace) || !Is_Safe_Segment(Name) {
		return None;
	}

	let Versions = Detail_Versions(
		Meta,
		Preferred,
		Download,
		Platform,
		Include_All,
		Options,
	);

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
	Search_With_Options(
		Query,
		Offset,
		Size,
		SortBy,
		SortOrder,
		Category,
		TargetPlatform,
		&Query_Options::default(),
	)
	.await
}

/// Optioned gallery search with pre-release and `engines.vscode`
/// compatibility filters. See `Search_With`.
///
/// # Errors
///
/// Same as `Search`.
pub async fn Search_With_Options(
	Query:&str,
	Offset:u64,
	Size:u64,
	SortBy:&str,
	SortOrder:&str,
	Category:&str,
	TargetPlatform:&str,
	Options:&Query_Options,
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
		.filter_map(|Entry| To_Extension(Entry, &Preferred, Options))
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
	Query_Internal(
		IDs,
		Version,
		TargetPlatform,
		true,
		&Query_Options::default(),
	)
	.await
}

/// Identifier query with pre-release and `engines.vscode` compatibility
/// filters. See `Query_With`.
///
/// # Errors
///
/// Same as `Query_With`.
pub async fn Query_With_Options(
	IDs:&[String],
	Version:&str,
	TargetPlatform:&str,
	Options:&Query_Options,
) -> Result<Vec<Value>, String> {
	Query_Internal(IDs, Version, TargetPlatform, true, Options).await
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
	Query_Internal(
		IDs,
		"",
		TargetPlatform,
		false,
		&Query_Options::default(),
	)
	.await
}

/// Multi-id query with pre-release and `engines.vscode` compatibility filters.
/// See `Query_Latest`.
///
/// # Errors
///
/// Same as `Query_With`.
pub async fn Query_Latest_Options(
	IDs:&[String],
	TargetPlatform:&str,
	Options:&Query_Options,
) -> Result<Vec<Value>, String> {
	Query_Internal(IDs, "", TargetPlatform, false, Options).await
}

/// Fetches one explicit version's detail body, trying the generic version
/// endpoint and then the platform-qualified endpoint.
async fn Fetch_Version_Body(
	Publisher:&str,
	Name:&str,
	Version:&str,
	Preferred:&str,
) -> Option<Value> {
	let Client = Client().ok()?;

	let Generic = format!(
		"{}/{Publisher}/{Name}/{Version}",
		Common::Probe::Gallery::Service
	);

	let mut Response = Client.get(&Generic).send().await.ok()?;

	if !Response.status().is_success() && Preferred != "universal" {
		let PlatformURL = format!(
			"{}/{Publisher}/{Name}/{Preferred}/{Version}",
			Common::Probe::Gallery::Service
		);

		if let Ok(Retry) = Client.get(&PlatformURL).send().await {
			if Retry.status().is_success() {
				Response = Retry;
			}
		}
	}

	if !Response.status().is_success() {
		return None;
	}

	Response.json::<Value>().await.ok()
}

/// Returns `Body` when its primary version passes the options' filters,
/// otherwise fetches the newest accepted version from `allVersions`. `None`
/// means the registry has no accepted version for this identifier.
async fn Select_Compatible_Body(
	Body:Value,
	Publisher:&str,
	Name:&str,
	Preferred:&str,
	Options:&Query_Options,
) -> Option<Value> {
	if !Options.Active() {
		return Some(Body);
	}

	let Primary_Version = Primary_Candidate(&Body).map(|Each| Each.Version);

	if let Some(Primary) = Primary_Candidate(&Body) {
		if Candidate_Accepted(&Primary, Options) {
			return Some(Body);
		}
	}

	let mut Candidates:Vec<Version_Candidate> = Version_Candidates(&Body)
		.into_iter()
		.filter(|Each| Candidate_Accepted(Each, Options))
		.collect();

	Candidates.sort_by(|Left, Right| {
		Compare_Version(&Right.Version, &Left.Version)
	});

	for Candidate in Candidates {
		if Primary_Version.as_deref() == Some(Candidate.Version.as_str()) {
			continue;
		}

		if let Some(Next) = Fetch_Version_Body(
			Publisher,
			Name,
			&Candidate.Version,
			Preferred,
		)
		.await
		{
			if let Some(Next_Primary) = Primary_Candidate(&Next) {
				if Candidate_Accepted(&Next_Primary, Options) {
					return Some(Next);
				}
			} else {
				return Some(Next);
			}
		}
	}

	None
}

/// Shared identifier query; `Include_All_Versions` controls whether each row
/// lists the registry's full `allVersions` map or only the primary version.
async fn Query_Internal(
	IDs:&[String],
	Version:&str,
	TargetPlatform:&str,
	Include_All_Versions:bool,
	Options:&Query_Options,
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

		let Body = match Select_Compatible_Body(
			Body,
			Publisher,
			Name,
			&Preferred,
			Options,
		)
		.await
		{
			Some(Body) => Body,

			None => continue,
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
				Options,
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
	Download_With_Options(
		Identifier,
		Version,
		TargetPlatform,
		&Query_Options::default(),
	)
	.await
}

/// Platform-aware download with pre-release and `engines.vscode`
/// compatibility filters. See `Download`.
///
/// # Errors
///
/// Same as `Download`, plus a checksum mismatch error when the registry
/// publishes a SHA-256 for the selected version and the downloaded bytes do
/// not match it.
pub async fn Download_With_Options(
	Identifier:&str,
	Version:&str,
	TargetPlatform:&str,
	Options:&Query_Options,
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

	let Meta = match Select_Compatible_Body(
		Meta,
		Publisher,
		Name,
		&Requested_Platform,
		Options,
	)
	.await
	{
		Some(Meta) => Meta,

		None => {
			return Err(format!(
				"gallery: no version of `{Identifier}` satisfies the requested \
				 pre-release/compatibility constraints"
			));
		},
	};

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

	if let Some(Expected) = Expected_SHA256(&Meta) {
		let Actual = Sha256_Hex(&Bytes);

		if !Actual.eq_ignore_ascii_case(&Expected) {
			return Err(format!(
				"gallery: checksum mismatch for `{Identifier}` v{Resolved}: \
				 expected {Expected}, got {Actual}"
			));
		}
	}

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

/// Whether `Text` is a 64-character hexadecimal SHA-256 digest.
fn Is_SHA256_Hex(Text:&str) -> bool {
	Text.len() == 64 && Text.chars().all(|Character| Character.is_ascii_hexdigit())
}

/// Extracts a published SHA-256 digest for the selected VSIX from the registry
/// metadata: top-level `sha256`/`checksum`/`hash`, `files.*`, or
/// `properties.*` (string or `{ sha256, value }` object). Non-digest values
/// are ignored so malformed metadata never blocks an install.
fn Expected_SHA256(Meta:&Value) -> Option<String> {
	fn Candidate(Value:&Value) -> Option<String> {
		match Value {
			Value::String(Text) if Is_SHA256_Hex(Text.trim()) => {
				Some(Text.trim().to_string())
			},

			Value::Object(Fields) => {
				for Key in ["sha256", "sha256sum", "hash", "value"] {
					if let Some(Text) = Fields.get(Key).and_then(Value::as_str) {
						if Is_SHA256_Hex(Text.trim()) {
							return Some(Text.trim().to_string());
						}
					}
				}

				None
			},

			_ => None,
		}
	}

	for Container in [Some(Meta), Meta.get("files"), Meta.get("properties")]
		.into_iter()
		.flatten()
	{
		for Key in ["sha256", "checksum", "hash"] {
			if let Some(Value) = Container.get(Key) {
				if let Some(Found) = Candidate(Value) {
					return Some(Found);
				}
			}
		}
	}

	None
}

/// Lowercase hexadecimal SHA-256 of a byte slice.
fn Sha256_Hex(Bytes:&[u8]) -> String {
	use sha2::{Digest as _, Sha256};

	hex::encode(Sha256::digest(Bytes))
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
