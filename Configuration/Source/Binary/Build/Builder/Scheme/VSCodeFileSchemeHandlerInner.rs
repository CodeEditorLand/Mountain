//! # LibraryMountain::Binary::Build::Builder::Scheme::VSCodeFileSchemeHandlerInner: vscode-file:// resolver
//!
//! ## Contract
//!
//! - `Fn(<AppHandle>, <Request>) -> Response`: strips the `vscode-file://`
//!   authority, normalizes the path, and serves the asset from the mmap cache
//!   for absolute OS paths, the embedded asset resolver, or the
//!   `ApplicationRoot` filesystem fallback, with MIME and CORS/COEP/CORP
//!   headers.
//! - Embedded assets are looked up in `Embedded_Cache` first: the decompressed
//!   bytes `asset_resolver().get()` returns are immutable for the process
//!   lifetime, so a repeat request copies the cached bytes into the response
//!   body instead of brotli-decompressing the asset again. The cache is only
//!   written when `Dev_Active::Fn()` is false (a live dev session keeps reading
//!   fresh files), and the decompressed `Asset.bytes` are moved, never copied
//!   twice.
//! - When `LandDevURL` is set and non-empty, paths under `Static/Application/`
//!   served by the `ApplicationRoot` fallback are read fresh with
//!   `std::fs::read` (bypassing `Cache::AssetMemoryMap::LoadOrInsert`) and sent
//!   with `Cache-Control: no-store` so a live dev session sees edited bytes;
//!   the embedded-asset and os-abs branches keep their existing behaviour.
//! - `MUST` answer `.map` requests with `204 No Content`, serve a JavaScript
//!   CSS shim for `.css` paths under `Static/Application/`, and support
//!   conditional `304` responses from `If-None-Match`.
//! - Refuses an unresolved path with a `404` error response (mechanism: final
//!   `BuildErrorResponse::Fn`).
//!
//! ## Limits
//!
//! - Does not reject `..` segments or enforce a containment boundary for
//!   resolved paths.
//! - Embedded-asset ETags are derived from compile-time metadata and the byte
//!   length only (`EmbeddedETag`); they are valid for the process lifetime.
//! - The decompressed-asset cache is bounded (96 MiB, 16 MiB per asset, 4096
//!   entries) and is skipped while a live dev URL is active.
//! - Brotli is served only when the cached entry exposes a `.br` sibling.
//!
//! Implementation detail: `NormalizePath`, `Dev_Active`, `CacheControlFor`,
//! `IfNoneMatchSatisfied`, `BuildNotModified` and `EmbeddedETag` are private
//! helpers used only by `Fn`.

/// Single-pass normalization of the post-authority resource path.
#[path = "VSCodeFileSchemeHandlerInner/NormalizePath.rs"]
pub mod NormalizePath;

/// POSIX absolute-path roots.
#[path = "VSCodeFileSchemeHandlerInner/PosixAbsoluteRoots.rs"]
pub mod PosixAbsoluteRoots;

/// Filesystem-absolute path predicate.
#[path = "VSCodeFileSchemeHandlerInner/IsAbsoluteOSPath.rs"]
pub mod IsAbsoluteOSPath;

/// Restore the leading separator for a POSIX absolute path.
#[path = "VSCodeFileSchemeHandlerInner/AbsoluteOSPath.rs"]
pub mod AbsoluteOSPath;

/// Live-dev-session predicate.
#[path = "VSCodeFileSchemeHandlerInner/Dev_Active.rs"]
pub mod Dev_Active;

/// Cache-Control policy for a resolved path.
#[path = "VSCodeFileSchemeHandlerInner/CacheControlFor.rs"]
pub mod CacheControlFor;

/// Conditional `If-None-Match` predicate.
#[path = "VSCodeFileSchemeHandlerInner/IfNoneMatchSatisfied.rs"]
pub mod IfNoneMatchSatisfied;

/// `304 Not Modified` response builder.
#[path = "VSCodeFileSchemeHandlerInner/BuildNotModified.rs"]
pub mod BuildNotModified;

/// Weak ETag for embedded asset bytes.
#[path = "VSCodeFileSchemeHandlerInner/EmbeddedETag.rs"]
pub mod EmbeddedETag;

/// Resolves a `vscode-file://` request to an asset response.
///
/// Returns the asset bytes with MIME and cache headers, a `204` for `.map`
/// probes, a JavaScript CSS shim for workbench CSS, or a `404` error response
/// when no source resolves the path.
pub(crate) fn Fn<R:tauri::Runtime>(
	AppHandle:&tauri::AppHandle<R>,

	Request:&tauri::http::request::Request<Vec<u8>>,
) -> Response<Vec<u8>> {

	let URI = Request.uri().to_string();

	// Per-asset-request line - every `<img src="vscode-file://...">` +
	// worker / wasm / font in the workbench fires through here. The
	// `scheme-assets` line below (opt-in tag) already captures the
	// same data; duplicating under `lifecycle` at the default level
	// just floods the log.
	dev_log!("scheme-assets", "[LandFix:VSCodeFile] Request: {}", URI);

	dev_log!("scheme-assets", "[SchemeAssets] request uri={}", URI);

	// Extract path from: vscode-file://<authority>/<path>
	//
	// The canonical workbench-side authority is `vscode-app` (used by
	// `FileAccess.uriToBrowserUri` for ALL workbench resources). But
	// `WebviewImplementation::asWebviewUri` rewrites local resource
	// URIs to use the extension's identifier as the authority - e.g.
	// `vscode-file://vscode.git/Volumes/.../extensions/git/media/icon.svg`.
	// The strip-prefix chain below covers both:
	//   1. Exact `vscode-app` authority (with or without trailing `/`)
	//   2. ANY other authority - we treat the post-authority path as the
	//      resource path and let the OS-absolute-root detection below serve it
	//      straight from disk. Without this fallback every extension-supplied
	//      webview asset (icons, scripts, stylesheets, fonts) returned 404
	//      because the strip yielded `""` and the asset_resolver lookup ran
	//      with an empty key.

	let CleanPath = NormalizePath::Fn(
		URI.strip_prefix("vscode-file://vscode-app/")
			.or_else(|| URI.strip_prefix("vscode-file://vscode-app"))
			.or_else(|| {
				// Generic `vscode-file://<authority>/<path>` - skip past the
				// `vscode-file://` scheme + the authority's first `/`.
				let After = URI.strip_prefix("vscode-file://")?;

				let SlashIdx = After.find('/')?;

				Some(&After[SlashIdx + 1..])
			})
			.unwrap_or(""),
	);

	// DevTools fetches `*.js.map` for every bundled script it loads
	// to render pretty stack traces. Our `Static/Application/` tree ships the
	// JS files without their `.map` siblings (esbuild's `sourcemap:false` path)
	// so those requests always 404. Short-circuit here with a clean
	// `204 No Content` - Chromium treats 204 as "no map available" and moves
	// on silently, avoiding both the noisy stderr lines and the filesystem
	// stat round-trip per request.
	if CleanPath.ends_with(".map") {
		return Builder::new()
			.status(204)
			.header("Access-Control-Allow-Origin", "*")
			.header("Cross-Origin-Resource-Policy", "cross-origin")
			.body(Vec::new())
			.unwrap_or_else(|_| {
				BuildErrorResponse::Fn(500, "Failed to build response")
			});
	}

	// CSS-as-JS shim: when a `.css` URL is requested through
	// `vscode-file://` (which happens for any unstripped raw `import
	// "./foo.css"` that VS Code's bundle still contains after
	// `workbench.js` switches `_VSCODE_FILE_ROOT` to the custom
	// scheme), the browser would refuse the response with
	// `'text/css' is not a valid JavaScript MIME type`. Service
	// Workers can't intercept custom-scheme requests, so we inline
	// the same JS shim the Worker SW emits on the localhost path:
	// invoke `_LOAD_CSS_WORKER` against the localhost-form path and
	// export an empty default. The SW + `<link>` fast-path then
	// loads the actual CSS bytes from `/Static/Application/...`.
	//
	// CRITICAL gate: only apply the shim for paths under
	// `Static/Application/` (i.e. workbench-internal CSS imports
	// that survive bundling as `import "./foo.css"`). Extension-
	// contributed CSS lives in absolute filesystem paths
	// (`Users/...`, `Volumes/...`, `Library/...`, etc.) and reaches
	// `vscode-file://` via `WebviewImplementation::asWebviewUri`.
	// Those `.css` files MUST be served as real `text/css` from
	// disk (the IsAbsoluteOSPath fallback below handles them) -
	// returning the JS shim instead silently breaks every
	// extension webview-ui that bundles its own stylesheet
	// (Roo: `webview-ui/build/assets/index.css`, Claude, GitLens,
	// Continue, etc. all use Vite/webpack and ship CSS bundles).
	// Without this gate the iframe loads no styles and the panel
	// renders as a transparent overlay over the workbench - the
	// classic "blank webview" symptom.
	if CleanPath.ends_with(".css")

		&& CleanPath.starts_with("Static/Application/")

	{
		let LocalPath = format!(
			"/Static/Application/{}",

			CleanPath.trim_start_matches("Static/Application/")
		);

		// Hot path: runs for every `vscode-file://` CSS request. The shim is
		// precompiled by `Script!` at build time; substitute the single
		// expression placeholder with a JSON string literal directly instead
		// of running the OXC parse/bind/emit pipeline (`Script::Bind`) per
		// request.
		let Body = Script!("Binary/Build/Builder/Scheme/CSSShim").replace(
			"__LAND_CSS_URL__",

			&serde_json::to_string(&LocalPath)
				.unwrap_or_else(|_| String::from("\"\"")),
		);

		dev_log!(
			"scheme-assets",

			"[LandFix:VSCodeFile] css-shim {} -> _LOAD_CSS_WORKER({})",

			CleanPath,

			LocalPath
		);

		return Builder::new()
			.status(200)
			.header("Content-Type", "application/javascript; charset=utf-8")
			.header("Access-Control-Allow-Origin", "*")
			.header("Cross-Origin-Resource-Policy", "cross-origin")
			.header("Cross-Origin-Embedder-Policy", "require-corp")
			.header("Cache-Control", "no-store")
			.body(Body.into_bytes())
			.unwrap_or_else(|_| {
				BuildErrorResponse::Fn(500, "Failed to build response")
			});
	}

	// Icon themes, grammars and other extension-contributed assets generate
	// URIs like `vscode-file://vscode-app/Volumes/<vol>/.../seti.woff` after
	// `FileAccess.uriToBrowserUri` rewrites a plain `file:///Volumes/...`
	// extension path. The authority `vscode-app` is followed directly by the
	// absolute filesystem path (sans leading `/`). Detect the well-known macOS
	// / Linux absolute-path roots and serve straight from disk instead of
	// trying to resolve them against `Sky/Target/` (where they do not
	// exist).

	if IsAbsoluteOSPath::Fn(&CleanPath) {
		// On Windows the drive-letter form (`C:/Users/...`) is already an
		// absolute path; prepending `/` would produce the invalid
		// `/C:/Users/...`. POSIX paths lost their leading separator at the
		// authority split and get it back.
		let AbsolutePath = AbsoluteOSPath::Fn(&CleanPath);

		dev_log!(
			"scheme-assets",

			"[LandFix:VSCodeFile] os-abs candidate {}",

			AbsolutePath
		);

		// Route through the mmap cache. First
		// hit on a path mmaps the file; subsequent hits are
		// wait-free DashMap reads. Brotli sibling (`<file>.br`)
		// is auto-discovered and served when the request offers
		// `Accept-Encoding: br`. The open itself is the existence
		// probe - `NotFound` is the miss path, so no separate
		// `exists()` / `is_file()` stat() pair runs per request.
		match Cache::AssetMemoryMap::LoadOrInsert::Fn(std::path::Path::new(
			&AbsolutePath,
		)) {
			Ok(Entry) => {
				let CacheControl = CacheControlFor::Fn(&CleanPath);

				if IfNoneMatchSatisfied::Fn(Request, &Entry.ETag) {
					dev_log!(
						"scheme-assets",

						"[LandFix:VSCodeFile] os-abs 304 {}",

						AbsolutePath
					);

					return BuildNotModified::Fn(&Entry.ETag, CacheControl);
				}

				let (Body, Encoding):(Vec<u8>, Option<&str>) = if Request
					.headers()
					.get("accept-encoding")
					.and_then(|V| V.to_str().ok())
					.map(|S| S.contains("br"))
					.unwrap_or(false)

				{
					match Entry.AsBrotliSlice() {
						Some(Slice) => (Slice.to_vec(), Some("br")),

						None => (Entry.AsSlice().to_vec(), None),
					}
				} else {
					(Entry.AsSlice().to_vec(), None)
				};

				dev_log!(
					"scheme-assets",

					"[LandFix:VSCodeFile] os-abs served {} ({}, {} bytes, \
					 encoding={:?})",
					AbsolutePath,

					Entry.MIME,

					Body.len(),

					Encoding
				);

				// `Cross-Origin-Resource-Policy: cross-origin` lets the
				// COEP-isolated webview iframe (which Mountain serves
				// from the `vscode-webview://` scheme with
				// `Cross-Origin-Embedder-Policy: require-corp`) load
				// these assets via `<script src=…>` / `<link href=…>`.
				// Without it WebKit refuses to expose the response to
				// the embedder document and the extension's React
				// bundle / CSS / fonts come up as cross-origin
				// resource-policy blocks.
				let mut B = Builder::new()
					.status(200)
					.header("Content-Type", Entry.MIME)
					.header("Access-Control-Allow-Origin", "*")
					.header("Cross-Origin-Resource-Policy", "cross-origin")
					.header("Cross-Origin-Embedder-Policy", "require-corp")
					.header("ETag", Entry.ETag.as_str())
					.header("Cache-Control", CacheControl);

				match Encoding {
					Some(Enc) => {
						B = B.header("Content-Encoding", Enc);
					},

					None => {},
				}

				return B.body(Body).unwrap_or_else(|_| {
					BuildErrorResponse::Fn(500, "Failed to build response")
				});
			},

			Err(Error) if Error.kind() == std::io::ErrorKind::NotFound => {
				dev_log!(
					"lifecycle",

					"warn: [LandFix:VSCodeFile] os-abs not on disk: {}",

					AbsolutePath
				);
			},

			Err(Error) => {
				dev_log!(
					"lifecycle",

					"warn: [LandFix:VSCodeFile] os-abs mmap failure {}: {}",

					AbsolutePath,

					Error
				);
			},
		}
	}

	dev_log!("lifecycle", "[LandFix:VSCodeFile] Resolved path: {}", CleanPath);

	// Resolve against the frontendDist directory
	// In production: embedded in the binary via asset_resolver
	// In debug: fall back to filesystem read from Sky/Target

	// `asset_resolver().get()` brotli-decompresses the embedded asset on every
	// call (`tauri` is built with `compression`). The decompressed bytes are
	// immutable for the process lifetime unless a live dev URL is active, so
	// `Embedded_Cache` keeps them and a repeat request pays one copy into the
	// response body instead of another decompression.
	let Embedded:Option<std::sync::Arc<[u8]>> =
		match super::Embedded_Cache::Get(&CleanPath) {
			Some(Cached) => Some(Cached),

			None => {
				match AppHandle.asset_resolver().get(CleanPath.clone()) {
					Some(Asset) => {
						if Dev_Active::Fn() {
							Some(std::sync::Arc::<[u8]>::from(Asset.bytes))
						} else {
							let Shared:std::sync::Arc<[u8]> =
								std::sync::Arc::from(Asset.bytes);

							super::Embedded_Cache::Insert(
								&CleanPath,

								Shared.clone(),
							);

							Some(Shared)
						}
					},

					None => None,
				}
			},
		};

	if let Some(Bytes) = Embedded {
		let MIME = MIMEFromExtension::Fn(&CleanPath);

		let CacheControl = CacheControlFor::Fn(&CleanPath);

		let ETag = EmbeddedETag::Fn(&CleanPath, Bytes.len());

		if IfNoneMatchSatisfied::Fn(Request, &ETag) {
			dev_log!(
				"scheme-assets",

				"[SchemeAssets] serve source=embedded path={} 304",

				CleanPath
			);

			return BuildNotModified::Fn(&ETag, CacheControl);
		}

		dev_log!(
			"lifecycle",

			"[LandFix:VSCodeFile] Serving (embedded) {} ({}, {} bytes)",

			CleanPath,

			MIME,

			Bytes.len()
		);

		dev_log!(
			"scheme-assets",

			"[SchemeAssets] serve source=embedded path={} mime={} bytes={}",

			CleanPath,

			MIME,

			Bytes.len()
		);

		return Builder::new()
			.status(200)
			.header("Content-Type", MIME)
			.header("Access-Control-Allow-Origin", "*")
			.header("Cross-Origin-Resource-Policy", "cross-origin")
			.header("Cross-Origin-Embedder-Policy", "require-corp")
			.header("ETag", ETag.as_str())
			.header("Cache-Control", CacheControl)
			.body(Bytes.to_vec())
			.unwrap_or_else(|_| {
				BuildErrorResponse::Fn(500, "Failed to build response")
			});
	}

	// Fallback: read from filesystem (dev mode where assets aren't embedded)

	match crate::IPC::WindServiceHandlers::Shared::Utilities::Path::ApplicationRoot::Get::Fn()

	{
		Some(Root) => {
			let FilesystemPath = std::path::Path::new(&Root).join(&CleanPath);

			// Live dev session: read `Static/Application/` bytes fresh on
			// every request and forbid caching so edited bytes are visible
			// without a rebuild or cache eviction.
			if Dev_Active::Fn() && CleanPath.starts_with("Static/Application/") {
				match std::fs::read(&FilesystemPath) {
					Ok(Body) => {
						let MIME = MIMEFromExtension::Fn(&CleanPath);

						dev_log!(
							"lifecycle",

							"[LandFix:VSCodeFile] Serving (dev-fresh) {} ({}, {} bytes)",

							CleanPath,

							MIME,

							Body.len()
						);

						return Builder::new()
							.status(200)
							.header("Content-Type", MIME)
							.header("Access-Control-Allow-Origin", "*")
							.header(
								"Cross-Origin-Resource-Policy",

								"cross-origin",
							)
							.header(
								"Cross-Origin-Embedder-Policy",

								"require-corp",
							)
							.header("Cache-Control", "no-store")
							.body(Body)
							.unwrap_or_else(|_| {
								BuildErrorResponse::Fn(
									500,

									"Failed to build response",
								)
							});
					},

					Err(Error)

						if Error.kind() == std::io::ErrorKind::NotFound => {},

					Err(Error) => {
						dev_log!(
							"lifecycle",

							"warn: [LandFix:VSCodeFile] Failed to read {}: {}",

							FilesystemPath.display(),

							Error
						);
					},
				}
			}

			// Mmap-cache the StaticRoot fallback
			// path so dev-mode workbench reloads pay the syscall
			// once per asset for the entire session. The open is the
			// existence probe - `NotFound` falls through to the 404
			// below without the former `exists()` / `is_file()`
			// double-stat.
			match Cache::AssetMemoryMap::LoadOrInsert::Fn(&FilesystemPath) {
				Ok(Entry) => {
					let CacheControl = CacheControlFor::Fn(&CleanPath);

					if IfNoneMatchSatisfied::Fn(Request, &Entry.ETag) {
						dev_log!(
							"scheme-assets",

							"[LandFix:VSCodeFile] fs-mmap 304 {}",

							CleanPath
						);

						return BuildNotModified::Fn(&Entry.ETag, CacheControl);
					}

					let (Body, Encoding):(Vec<u8>, Option<&str>) = if Request
						.headers()
						.get("accept-encoding")
						.and_then(|V| V.to_str().ok())
						.map(|S| S.contains("br"))
						.unwrap_or(false)

					{
						match Entry.AsBrotliSlice() {
							Some(Slice) => (Slice.to_vec(), Some("br")),

							None => (Entry.AsSlice().to_vec(), None),
						}
					} else {
						(Entry.AsSlice().to_vec(), None)
					};

					dev_log!(
						"lifecycle",

						"[LandFix:VSCodeFile] Serving (fs-mmap) {} ({}, {} \
						 bytes, encoding={:?})",
						CleanPath,

						Entry.MIME,

						Body.len(),

						Encoding
					);

					// `Cross-Origin-Resource-Policy: cross-origin` lets the
					// COEP-isolated webview iframe (which Mountain serves
					// from the `vscode-webview://` scheme with
					// `Cross-Origin-Embedder-Policy: require-corp`) load
					// these assets via `<script src=…>` / `<link href=…>`.
					// Without it WebKit refuses to expose the response to
					// the embedder document and the extension's React
					// bundle / CSS / fonts come up as cross-origin
					// resource-policy blocks.
					let mut B = Builder::new()
						.status(200)
						.header("Content-Type", Entry.MIME)
						.header("Access-Control-Allow-Origin", "*")
						.header("Cross-Origin-Resource-Policy", "cross-origin")
						.header("Cross-Origin-Embedder-Policy", "require-corp")
						.header("ETag", Entry.ETag.as_str())
						.header("Cache-Control", CacheControl);

					match Encoding {
						Some(Enc) => {
							B = B.header("Content-Encoding", Enc);
						},

						None => {},
					}

					return B.body(Body).unwrap_or_else(|_| {
						BuildErrorResponse::Fn(500, "Failed to build response")
					});
				},

				Err(Error) if Error.kind() == std::io::ErrorKind::NotFound => {
				},

				Err(Error) => {
					dev_log!(
						"lifecycle",

						"warn: [LandFix:VSCodeFile] Failed to read {}: {}",

						FilesystemPath.display(),

						Error
					);
				},
			}
		},

		None => {},
	}

	dev_log!(
		"lifecycle",

		"warn: [LandFix:VSCodeFile] Not found: {} (resolved: {})",

		URI,

		CleanPath
	);

	BuildErrorResponse::Fn(404, &format!("Not Found: {}", CleanPath))
}

use tauri::http::response::{Builder, Response};

use super::{super::State::Response::BuildErrorResponse, MIMEFromExtension};

use crate::dev_log;
