//! # LibraryMountain::ExtensionManagement::Gallery: Open VSX gallery client
//!
//! ## Contract
//!
//! - `Search::Fn(<Query>, <Offset>, <Size>) -> Result<Value, String>`: queries
//!   the Open VSX search endpoint and returns `{galleryExtensions, total}`. A
//!   blank query asks the registry for the most-installed extensions
//!   (`sortBy=downloadCount`, `sortOrder=desc`) so the workbench's default
//!   Marketplace view has content.
//! - `Search_With::Fn(<Query>, <Offset>, <Size>, <SortBy>, <SortOrder>,
//!   <Category>, <TargetPlatform>) -> Result<Value, String>`: the optioned
//!   search. `SortBy` accepts the workbench's enum spellings (`InstallCount`,
//!   `PublishedDate`, `AverageRating`, `WeightedRating`, `LastUpdatedDate`) and
//!   the registry's (`downloadCount`, `timestamp`, `averageRating`);
//!   `SortOrder` accepts `Ascending`/`Descending` or `asc`/`desc`; `Category`
//!   filters server-side; `TargetPlatform` orders every extension's `versions`
//!   so the host/requested platform build comes first (it is not sent as the
//!   registry's `targetPlatform` filter, which drops universal-only
//!   extensions). `Title`/`PublisherName` are sorted client-side on the page.
//! - `Search_With_Options::Fn` extracts `category:`, `tag:` and `featured`
//!   terms from the free-text query (`Options::Search_Filters`); a `tag:`
//!   filter keeps only entries whose detail tags name every requested tag,
//!   `featured` is refused (the Open VSX registry has no featured set),
//!   `Options.Exclude` removes listed identifiers from the page and
//!   `Options.Source` is logged as the request source. A caller-supplied
//!   `Category` wins over an extracted one.
//! - `Search_With_Options::Fn(..., <Options>)`, `Query_With_Options::Fn(<IDs>,
//!   <Version>, <TargetPlatform>, <Options>)`, `Query_Latest_Options::Fn` and
//!   `Download_With_Options::Fn`: the same calls with
//!   `Options::Query_Options::OptionsQuery_Options` (`ProductVersion`,
//!   `IncludePreRelease`, `Compatible`). When `IncludePreRelease` is false,
//!   pre-release rows are dropped before the newest version is chosen; when
//!   `Compatible` and `ProductVersion` are set, `engines.vscode` is evaluated
//!   with
//!   `Hosted::ExtensionCompatibility::Engine::Is_Engine_Compatible::Fn` and an
//!   incompatible primary version falls back to the newest compatible version
//!   named by `allVersions`.
//!   `Options::Query_Options::OptionsQuery_Options::From_Args` reads the
//!   options from argument objects (`productVersion`,
//!   `preRelease`/`includePreRelease`, `compatible`, `exclude`, `source` and
//!   `verifySignature`/`donotVerifySignature`, including an extension
//!   envelope's `properties` for the version-selection fields).
//! - Engine-range and version policy live in the one
//!   `Hosted::ExtensionCompatibility` owner:
//!   `Engine::Is_Engine_Compatible::Fn`, `Engine::Engine_Range_Allows::Fn`,
//!   their `_At` product-date forms, `Version::Is_PreRelease::Fn`,
//!   `Version::Compare_Version::Fn`, `TargetPlatform::Platform_Rank::Fn`,
//!   `TargetPlatform::Preferred_Platform::Fn`,
//!   `TargetPlatform::Current_Target_Platform::Fn` and
//!   `TargetPlatform::Is_Safe_Registry_Segment::Fn` are called directly by the
//!   gallery code and by callers; Mountain keeps no parallel facade.
//! - `Query::Fn(<IDs>) -> Result<Vec<Value>, String>` / `Query_With::Fn(<IDs>,
//!   <Version>, <TargetPlatform>)`: fetches one registry entry per
//!   `publisher.name` identifier, skipping unknown or malformed ids. Each row
//!   lists every version the registry's `allVersions` map names and its primary
//!   version carries the host/requested platform download.
//!   `Query_Latest::Fn(<IDs>, <TargetPlatform>)` returns only the primary
//!   version per row for multi-id lookups that read `versions[0]`.
//! - Every `versions` row carries the row's VSIX package file plus, when the
//!   registry names them, a `Microsoft.VisualStudio.Services.VsixSignature`
//!   asset (`files.signature` or `files["Microsoft.VisualStudio.Services.
//!   VsixSignature"]` or top-level `signature`) and one
//!   `Microsoft.VisualStudio.Code.Translation.<LOCALE>` asset per
//!   `files.translations` / `files["Microsoft.VisualStudio.Code.Translation.
//!   <LOCALE>"]` entry. The workbench substitute derives `isSigned` and
//!   `assets.coreTranslations` from these files.
//! - `Download::Fn(<Identifier>, <Version>) -> Result<Value, String>` /
//!   `Download_With::Fn(<Identifier>, <Version>, <TargetPlatform>)`: fetches
//!   metadata, selects the platform-specific asset from the registry's
//!   `downloads` map (falling back to the universal `files.download`), writes
//!   the VSIX atomically under `<FiddeeRoot>/cache/extensions/` and returns a
//!   `file://` URI component. When `Options.VerifySignature` is true (the
//!   default) and the selected metadata names a signature archive
//!   (`files.signature`, `files["Microsoft.VisualStudio.Services.VsixSignature"]`
//!   or top-level `signature`), the archive is fetched, staged beside the VSIX
//!   and checked with `VSIXInstaller::Verify::Verify_Signature_Archive::Fn`
//!   before the VSIX becomes the cache entry; a failed fetch or check fails the
//!   download and removes the staged VSIX. An unsigned package stays acceptable
//!   (logged), mirroring the upstream downloader's `NotSigned` status.
//!   `verifySignature: false` or `donotVerifySignature: true` in the options
//!   skips the check.
//! - A published SHA-256 digest (`sha256`/`checksum`/`hash` at the top level,
//!   under `files`, or under `properties`) is verified against the downloaded
//!   bytes before the cache file is written; a mismatch fails the download.
//! - `API::Translation::CoreTranslation::Fn(<Identifier>, <Version>,
//!   <TargetPlatform>, <Language>, <Options>) -> Result<Option<Value>,
//!   String>`: reads the locale's
//!   `Microsoft.VisualStudio.Code.Translation.<LOCALE>` file asset from the
//!   identifier's gallery row and answers its parsed JSON, or `None` when the
//!   row, asset, fetch or parse is unavailable. A non-HTTP translation URL is
//!   refused.
//! - `ControlManifest::Fn() -> Value`: returns the empty control-manifest
//!   shape.
//! - Refuses an empty id, an unsafe identifier/version/platform segment (`/`,
//!   `\`, `..`, control or Windows-reserved characters) and registry, parse,
//!   missing-asset or write failures with `Err(String)` naming the step
//!   (mechanism: `Result`/`map_err`).
//!
//! ## Limits
//!
//! - `Query::Fn` skips per-id non-success responses or unreadable bodies rather
//!   than returning an error.
//! - `Search::Fn` drops entries missing `namespace` or `name`.
//! - `Download::Fn` verifies a published SHA-256 digest when the metadata
//!   carries one and verifies a registry-published signature archive when one
//!   is named, through `VSIXInstaller::Verify::Verify_Signature_Archive::Fn`,
//!   which verifies the CMS/PKCS#7 signature and manifest digests but not
//!   signer trust (no certificate chain, revocation or timestamp policy; trust
//!   remains the install `requireTrusted` operator-pin decision). A package
//!   without a published digest or signature archive stays unverified (logged).
//!   The write is staged through a hidden sibling temporary file so a failed
//!   fetch, checksum or write leaves the previous cache file intact; when the
//!   direct rename fails (Windows refuses to rename onto an existing file) the
//!   previous cache file is moved aside to a hidden backup, the new file is
//!   renamed into place, and the backup is restored if that rename fails, so a
//!   failed replace no longer empties the cache. A crash between those two
//!   renames can still leave only the hidden backup, and a crash while writing
//!   can leave the hidden temp file; neither is treated as a cache entry.
//! - Readme/changelog text is not fetched here: the workbench's substitute
//!   gallery fetches it through `extensionsGallery.resourceUrlTemplate`.
//! - Versions other than the primary one in `versions` carry their own
//!   `targetPlatform`/download URL when the registry's `allVersions` rows
//!   include them, otherwise `universal` with no download URL.
//! - Search rows carry only the latest version's platform variants; `Query::Fn`
//!   rows list every version from the registry's `allVersions` map.
//! - `TargetPlatform` defaults to the host platform when omitted, so a
//!   platform-specific extension gets its matching build without the caller
//!   naming the platform.
//! - `Options::Query_Options::OptionsQuery_Options` defaults to
//!   `IncludePreRelease = true` and `Compatible = false` so callers that do not
//!   pass options keep the legacy latest-version behaviour, and to
//!   `VerifySignature = true`, `Exclude = []` and `Source = ""`. Rest's gallery
//!   substitute forwards `productVersion`, `preRelease`/`includePreRelease`,
//!   `compatible`, `exclude`, `source` and (single-id) `version` for the
//!   filters to take effect end to end.
//! - A `tag:` filter costs one detail read per surviving page entry (Open VSX
//!   search entries carry no tags), and both tag and `exclude` filtering happen
//!   client-side after the registry page, so the reported `total` stays the
//!   registry total and a page can return fewer rows than requested.

/// Shared HTTP client, version-body fetch and unique temp names.
pub mod Transport;

/// Version-selection options (`Query_Options`).
pub mod Options;

/// Version candidates, rows and gallery extension shapes.
pub mod Version;

/// Sort key and order normalisation.
pub mod Sort;

/// Search, query, download and control-manifest entry points.
pub mod API;

#[cfg(test)]
mod Test;
