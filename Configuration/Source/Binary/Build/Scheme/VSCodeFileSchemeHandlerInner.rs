//! # LibraryMountain::Binary::Build::Scheme::VSCodeFileSchemeHandlerInner: vscode-file:// resolver
//!
//! ## Contract
//!
//! - `Fn(<AppHandle>, <Request>) -> Response`: strips the `vscode-file://`
//!   authority, normalizes the path, and serves the asset from the mmap cache
//!   for absolute OS paths, the embedded asset resolver, or the
//!   `ApplicationRoot` filesystem fallback, with MIME and CORS/COEP/CORP
//!   headers.
//! - When `LandDevURL` is set and non-empty, paths under `Static/Application/`
//!   served by the `ApplicationRoot` fallback are read fresh with
//!   `std::fs::read` (bypassing `Cache::AssetMemoryMap::LoadOrInsert`) and sent
//!   with `Cache-Control: no-store` so a live dev session sees edited bytes;
//!   the embedded-asset and os-abs branches keep their existing behaviour.
//! - `MUST` answer `.map` requests with `204 No Content`, serve a JavaScript
//!   CSS shim for `.css` paths under `Static/Application/`, and support
//!   conditional `304` responses from `If-None-Match`.
//! - Refuses an unresolved path with a `404` error response (mechanism: final
//!   `BuildErrorResponse`).
//!
//! ## Limits
//!
//! - Does not reject `..` segments or enforce a containment boundary for
//!   resolved paths.
//! - Embedded-asset ETags are memoized by path and ignore later byte changes.
//! - Brotli is served only when the cached entry exposes a `.br` sibling.
//!
//! Implementation detail: `NormalizePath`, `Dev_Active`, `CacheControlFor`,
//! `IfNoneMatchSatisfied`, `BuildNotModified` and `EmbeddedETag` are private
//! helpers used only by `Fn`.

use tauri::http::response::{Builder, Response};

use super::{BuildErrorResponse, MIMEFromExtension};

use crate::dev_log;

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

	let CleanPath = NormalizePath(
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
				BuildErrorResponse(500, "Failed to build response")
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

		let Body = Script!("Binary/Build/Scheme/CSSShim")
			.replace("__LAND_CSS_URL__", &format!("{:?}", LocalPath));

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
				BuildErrorResponse(500, "Failed to build response")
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

	if IsAbsoluteOSPath(&CleanPath) {
		// On Windows the drive-letter form (`C:/Users/...`) is already an
		// absolute path; prepending `/` would produce the invalid
		// `/C:/Users/...`. POSIX paths lost their leading separator at the
		// authority split and get it back.
		let AbsolutePath = AbsoluteOSPath(&CleanPath);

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
				let CacheControl = CacheControlFor(&CleanPath);

				if IfNoneMatchSatisfied(Request, &Entry.ETag) {
					dev_log!(
						"scheme-assets",

						"[LandFix:VSCodeFile] os-abs 304 {}",

						AbsolutePath
					);

					return BuildNotModified(&Entry.ETag, CacheControl);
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

					Entry.Mime,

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
					.header("Content-Type", Entry.Mime)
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
					BuildErrorResponse(500, "Failed to build response")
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

	match AppHandle.asset_resolver().get(CleanPath.clone()) {
		Some(Asset) => {
			let Mime = MIMEFromExtension::Fn(&CleanPath);

			let CacheControl = CacheControlFor(&CleanPath);

			let ETag = EmbeddedETag(&CleanPath, &Asset.bytes);

			if IfNoneMatchSatisfied(Request, &ETag) {
				dev_log!(
					"scheme-assets",

					"[SchemeAssets] serve source=embedded path={} 304",

					CleanPath
				);

				return BuildNotModified(&ETag, CacheControl);
			}

			dev_log!(
				"lifecycle",

				"[LandFix:VSCodeFile] Serving (embedded) {} ({}, {} bytes)",

				CleanPath,

				Mime,

				Asset.bytes.len()
			);

			dev_log!(
				"scheme-assets",

				"[SchemeAssets] serve source=embedded path={} mime={} bytes={}",

				CleanPath,

				Mime,

				Asset.bytes.len()
			);

			return Builder::new()
				.status(200)
				.header("Content-Type", Mime)
				.header("Access-Control-Allow-Origin", "*")
				.header("Cross-Origin-Resource-Policy", "cross-origin")
				.header("Cross-Origin-Embedder-Policy", "require-corp")
				.header("ETag", ETag.as_str())
				.header("Cache-Control", CacheControl)
				.body(Asset.bytes.to_vec())
				.unwrap_or_else(|_| {
					BuildErrorResponse(500, "Failed to build response")
				});
		},

		None => {},
	}

	// Fallback: read from filesystem (dev mode where assets aren't embedded)

	match crate::IPC::WindServiceHandlers::Utilities::ApplicationRoot::Get::Fn()

	{
		Some(Root) => {
			let FilesystemPath = std::path::Path::new(&Root).join(&CleanPath);

			// Live dev session: read `Static/Application/` bytes fresh on
			// every request and forbid caching so edited bytes are visible
			// without a rebuild or cache eviction.
			if Dev_Active() && CleanPath.starts_with("Static/Application/") {
				match std::fs::read(&FilesystemPath) {
					Ok(Body) => {
						let Mime = MIMEFromExtension::Fn(&CleanPath);

						dev_log!(
							"lifecycle",

							"[LandFix:VSCodeFile] Serving (dev-fresh) {} ({}, {} bytes)",

							CleanPath,

							Mime,

							Body.len()
						);

						return Builder::new()
							.status(200)
							.header("Content-Type", Mime)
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
								BuildErrorResponse(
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
					let CacheControl = CacheControlFor(&CleanPath);

					if IfNoneMatchSatisfied(Request, &Entry.ETag) {
						dev_log!(
							"scheme-assets",

							"[LandFix:VSCodeFile] fs-mmap 304 {}",

							CleanPath
						);

						return BuildNotModified(&Entry.ETag, CacheControl);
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

						Entry.Mime,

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
						.header("Content-Type", Entry.Mime)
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
						BuildErrorResponse(500, "Failed to build response")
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

	BuildErrorResponse(404, &format!("Not Found: {}", CleanPath))
}

/// Single-pass normalization of the post-authority resource path.
///
/// 1. Truncate at the first `?` or `#` so filesystem and asset-resolver lookups
///    operate on a clean path component. Roo's runtime sourcemap-probe (`vZt`
///    in its bundle) fetches `<src>?source-map=true`, which would otherwise hit
///    the asset resolver as a literal `index.js?source-map=true` filename and
///    either 404 or fall through to the SPA-fallback `index.html`. With the
///    strip, `index.js?source-map=true` becomes `index.js`.
/// 2. Strip the `Static/Application/out/` or `Static/Application//out/` prefix
///    when present - our assets live at `Static/Application/vs/`, not under
///    `Static/Application/out/`.
/// 3. Remap `Static/node_modules/` to `Static/Application/node_modules/`. VS
///    Code's `nodeModulesPath = 'vs/../../node_modules'` resolves `../../` from
///    `Static/Application/vs/` up to `Static/`; the browser canonicalizes this
///    to `Static/node_modules/`, but our files live at
///    `Static/Application/node_modules/`.
///
/// The prefixes are mutually exclusive, so one nested `match` applies the
/// rewrite.
fn NormalizePath(FilePath:&str) -> String {

	let WithoutQuery = match FilePath.find(['?', '#']) {
		Some(Index) => &FilePath[..Index],

		None => FilePath,
	};

	match WithoutQuery.strip_prefix("Static/Application//out/") {
		Some(Rest) => {
			format!("Static/Application/{}", Rest)
		},

		_ => {
			match WithoutQuery.strip_prefix("Static/Application/out/") {
				Some(Rest) => {
					format!("Static/Application/{}", Rest)
				},

				_ => {
					match WithoutQuery.strip_prefix("Static/node_modules/") {
						Some(Rest) => {
							format!("Static/Application/node_modules/{}", Rest)
						},

						_ => WithoutQuery.to_string(),
					}
				},
			}
		},
	}
}

/// The POSIX absolute-path roots a `vscode-file://vscode-app/` request can
/// carry after the authority split (the leading `/` is part of the URI
/// authority separator, not the path).
const PosixAbsoluteRoots:&[&str] = &[
	"Volumes/",

	"Users/",

	"Library/",

	"System/",

	"Applications/",

	"private/",

	"tmp/",

	"var/",

	"etc/",

	"opt/",

	"home/",

	"usr/",

	"srv/",

	"mnt/",

	"root/",
];

/// True when `CleanPath` is a filesystem-absolute path with its leading
/// separator stripped: a known POSIX root, or on Windows a drive-letter path
/// (`C:/...` / `c:/...`).
fn IsAbsoluteOSPath(CleanPath:&str) -> bool {

	if PosixAbsoluteRoots.iter().any(|Prefix| CleanPath.starts_with(Prefix)) {
		return true;
	}

	#[cfg(windows)]
	{
		let Bytes = CleanPath.as_bytes();

		return Bytes.len() >= 3
			&& Bytes[0].is_ascii_alphabetic()

			&& Bytes[1] == b':'
			&& matches!(Bytes[2], b'/' | b'\\');
	}

	#[cfg(not(windows))]
	{
		false
	}
}

/// Restores the leading separator stripped from a POSIX absolute path; a
/// Windows drive path is already absolute and is returned unchanged.
fn AbsoluteOSPath(CleanPath:&str) -> String {

	#[cfg(windows)]
	{
		let Bytes = CleanPath.as_bytes();

		if Bytes.len() >= 3
			&& Bytes[0].is_ascii_alphabetic()

			&& Bytes[1] == b':'
			&& matches!(Bytes[2], b'/' | b'\\')

		{
			return CleanPath.to_string();
		}
	}

	format!("/{}", CleanPath)
}

/// True when `LandDevURL` is set and non-empty (live dev session). In that
/// mode the `ApplicationRoot` fallback reads `Static/Application/` files fresh
/// and sends `Cache-Control: no-store` instead of the immutable policy below.
fn Dev_Active() -> bool {

	!crate::Route::Dev_URL().is_empty()
}

/// Cache-Control policy for a resolved path: `no-store` for every response.
/// The WebView must never serve a cached module/product.json from an earlier
/// session or earlier dev edit; the handler's own in-process asset map already
/// avoids re-reading embedded bytes on every request, and the dev path reads
/// files fresh from disk.
fn CacheControlFor(_CleanPath:&str) -> &'static str { "no-store" }

/// True when the request carries an `If-None-Match` header that
/// matches `ETag` (exact tag match or `*`).
fn IfNoneMatchSatisfied(
	Request:&tauri::http::request::Request<Vec<u8>>,

	ETag:&str,
) -> bool {

	Request
		.headers()
		.get("if-none-match")
		.and_then(|Value| Value.to_str().ok())
		.map(|Header| {
			Header.split(',').any(|Candidate| {
				let Trimmed = Candidate.trim();

				Trimmed == "*" || Trimmed == ETag
			})
		})
		.unwrap_or(false)
}

/// `304 Not Modified` carrying `ETag`, `Cache-Control`,
/// `Access-Control-Allow-Origin` and `Cross-Origin-Resource-Policy` with an
/// empty body.
fn BuildNotModified(ETag:&str, CacheControl:&str) -> Response<Vec<u8>> {

	Builder::new()
		.status(304)
		.header("ETag", ETag)
		.header("Cache-Control", CacheControl)
		.header("Access-Control-Allow-Origin", "*")
		.header("Cross-Origin-Resource-Policy", "cross-origin")
		.body(Vec::new())
		.unwrap_or_else(|_| BuildErrorResponse(500, "Failed to build response"))
}

/// Weak ETag for embedded (asset_resolver) bytes. Embedded assets have no
/// mtime, so hash the content once per path and memoize the tag; the format
/// matches the mmap-cache `W/"<a>-<b>"` shape. Memoization is keyed only by
/// path and does not invalidate when the bytes change.
fn EmbeddedETag(CleanPath:&str, Bytes:&[u8]) -> String {

	use std::{hash::Hasher, sync::OnceLock};

	use bbtree::BBTreeMap;

	static Tags:OnceLock<BBTreeMap<String, String>> = OnceLock::new();

	let Map = Tags.get_or_init(|| BBTreeMap::new());

	match Map.read(CleanPath, |_, Tag| Tag.clone()) {
		Some(Existing) => {
			return Existing;
		},

		None => {},
	}

	let mut Hash = std::collections::hash_map::DefaultHasher::new();

	Hash.write(Bytes);

	let Tag = format!("W/\"{:x}-{:x}\"", Hash.finish(), Bytes.len());

	let _ = Map.insert(CleanPath.to_string(), Tag.clone());

	Tag
}
