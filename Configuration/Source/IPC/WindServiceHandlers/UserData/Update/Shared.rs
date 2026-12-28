//! # LibraryMountain::IPC::WindServiceHandlers::UserData::Update::Shared: feed and cache
//!
//! ## Contract
//!
//! - `Current_Version() -> String`: the product version from
//!   `Common::Generated::BuildInfo::Version`.
//! - `Latest_Release() -> Result<Value, String>`: fetches the product's latest
//!   release feed and returns `{ tag, url, publishedAt, assets }` with each
//!   asset `{ name, url, size }`.
//! - `Compare_Version(&str, &str) -> Ordering`: compares dotted version
//!   segments numerically, ignoring a leading `v` and a `-` pre-release suffix;
//!   a segment with no leading digits compares as `0`.
//! - `Platform_Asset(&[Value]) -> Option<(String, String)>`: returns the
//!   original-cased name and URL of the first installer asset whose name
//!   contains a token for this OS and architecture; checksum and signature
//!   sidecars (`*.sha256`, `*.sig`, `*.asc`) are skipped.
//! - `Cache_Directory() -> PathBuf`: `~/.fiddee/cache/updates`.
//! - `Download_Asset(&str, &str) -> Result<PathBuf, String>`: fetches the URL
//!   whole, writes it to a hidden `.partial` sibling and renames it onto the
//!   cache path, returning the file path.
//! - `Cached_Installer() -> Option<PathBuf>`: the cached installer with the
//!   highest version parsed from its file name (newest modification time breaks
//!   ties); unversioned files are used only when no versioned file exists,
//!   again by newest modification time.
//! - `Is_Cached(&Path) -> bool`: whether the canonical path (falling back to a
//!   lexical check when canonicalisation fails) starts with the cache
//!   directory.
//! - `Version_From_Name(&str) -> Option<String>`: the first dotted numeric run
//!   (at least two segments) in an installer file name.
//! - `Verify_Installer(&Path) -> Result<(), String>`: refuses a path outside
//!   the cache, a checksum sidecar passed as an installer, a
//!   missing/non-file/empty installer, and a package whose optional
//!   `<name>.sha256` sidecar does not match the file's SHA-256.
//! - `Open_Installer() -> Result<PathBuf, String>`: selects the highest
//!   versioned cached installer, refuses one whose parsed version is not newer
//!   than `Current_Version`, verifies it and opens it with the platform opener;
//!   refuses an empty cache, a non-newer installer, a failed verification or an
//!   opener failure.
//! - `Open_Installer_Path(&Path) -> Result<(), String>`: verifies a specific
//!   cache path (no version comparison) and opens it; used by
//!   `_applySpecificUpdate` after staging.
//! - `MUST` route every update handler through these helpers so they agree on
//!   what "latest" means and where a download lands.
//! - Refuses a feed that is unreachable, non-success or without `tag_name` with
//!   `Err(String)` naming the step (mechanism: `map_err`/`ok_or_else`).
//!
//! ## Limits
//!
//! - `Download_Asset` refuses a non-success HTTP status before writing the
//!   body.
//! - `Download_Asset` itself does not compare the body length with the release
//!   asset's `size`; `DownloadUpdate` performs that comparison on the returned
//!   file and removes a mismatched download.
//! - `DownloadUpdate` fetches a release's optional `<asset>.sha256` sidecar
//!   asset into the cache beside the installer so `Verify_Installer` can check
//!   it at apply time; a release without that asset is only size-checked.
//! - `Platform_Asset` matches by substring and takes the first hit; it does not
//!   verify that the asset is a runnable installer beyond skipping metadata
//!   sidecars.
//! - `Cached_Installer` parses versions from file names; a release asset whose
//!   name carries no dotted version falls back to modification-time ordering.
//!   Unreadable entries are ignored.
//! - Installer verification is the cache-containment/non-empty check plus an
//!   optional `<name>.sha256` sidecar. The GitHub release feed carries no
//!   manifest checksum or signature, so a package without a sidecar is not
//!   cryptographically verified.
//! - `Cached_Installer` and `Verify_Installer` ignore `.partial` files left by
//!   an interrupted download; a later download of the same asset name replaces
//!   them.

pub mod Contract;

pub mod Version;

pub mod Cache;

pub mod Installer;
