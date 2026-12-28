//! # LibraryMountain::Binary::Build::Builder::Scheme: custom URI scheme handlers
//!
//! ## Contract
//!
//! - `Entry::ParseLandURI::Fn(<URI>) -> Result<(String, String), String>`:
//!   splits a `land://` URI into domain and path.
//! - `Entry::LandSchemeHandler::Fn(<Request>) -> Response`: routes `land://`
//!   requests to the registered local service through `LandSchemeHandler::Fn`.
//! - `Entry::VSCodeFileSchemeHandler::Fn(<AppHandle>, <Request>) -> Response`:
//!   resolves `vscode-file://` requests via `VSCodeFileSchemeHandlerInner::Fn`,
//!   catching panics as 500 responses.
//! - `Entry::VSCodeWebviewSchemeHandler::Fn(<AppHandle>, <Request>) ->
//!   Response`: resolves `vscode-webview://` requests via
//!   `VSCodeWebviewSchemeHandlerInner::Fn`, catching panics as 500 responses.
//! - `MUST` keep the handler children (`AssetTable`, `Embedded_Cache`,
//!   `ForwardHTTPRequest`, `LandSchemeHandler`, `MIMEFromExtension`,
//!   `ParseHTTPResponse`, `VSCodeFileSchemeHandlerInner`,
//!   `VSCodeWebviewSchemeHandlerInner`) and `Entry` under the `Handlers`
//!   category, and the `Cache`, `Registry`, `Response` and `DNSPort` state
//!   modules under the `State` category.
//! - `AssetTable` resolves MIME rows and the `Cacheable`/`AssetRequest` policy
//!   flags from the compile-time `Generated_Asset_Tables::MIME_ROWS`
//!   (`Maintain.AssetTables`); `MIMEFromExtension`, `ShouldCache` and
//!   `LandSchemeHandler` keep no extension list of their own.
//! - `Embedded_Cache` keeps the decompressed bytes of embedded assets that
//!   `asset_resolver().get()` would otherwise brotli-decompress on every
//!   request; the asset resolvers consult it only when `Dev_Active::Fn` is
//!   false, so a live dev session keeps reading fresh files.
//! - Refuses a `land://` URI without the scheme prefix in
//!   `Entry::ParseLandURI::Fn` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - `Registry::InitServiceRegistry::Fn` and
//!   `Registry::RegisterLandService::Fn` do not report failure; they log and
//!   return when the registry lock is poisoned or unset.
//! - The static-asset cache keeps at most `Cache::MaxCacheEntries::Const`
//!   responses, expires entries after `Cache::CacheTTL::Const`, and evicts the
//!   oldest entry when full; a cache hit past its TTL is removed and refetched.
//! - `Entry::Scheme::Fn()` idempotently initializes the static-asset cache and
//!   installs an empty default service registry only when none is present.
//!
//! Cohesive mechanism: the global service `Registry::Registry::Static`,
//! static-asset `Cache::Cache::Static`, URI parser, response builders and
//! scheme entry points share process-wide state and are called by the handler
//! children.
//!
//! ## Categories
//!
//! - `State` groups the process-wide state and response builders: `Cache`,
//!   `Registry`, `Response` and `DNSPort`.
//! - `Handlers` groups the URI entry points, router and asset resolvers:
//!   `AssetTable`, `Embedded_Cache`, `Entry`, `ForwardHTTPRequest`,
//!   `LandSchemeHandler`, `MIMEFromExtension`, `ParseHTTPResponse`,
//!   `VSCodeFileSchemeHandlerInner` and `VSCodeWebviewSchemeHandlerInner`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`Scheme::<Child>`) remains valid.
//!
//! Schema index: this file declares its categories and holds no definition of
//! its own.

pub mod State;

pub mod Handlers;

pub use State::*;

pub use Handlers::*;
