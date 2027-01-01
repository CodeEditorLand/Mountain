//! # LibraryMountain::Binary::Build::Builder::Scheme::VSCodeWebviewSchemeHandlerInner: vscode-webview:// resolver
//!
//! ## Contract
//!
//! - `Fn(<AppHandle>, <Request>) -> Response`: strips the `vscode-webview://`
//!   authority, query and fragment, rejects an empty path or one containing
//!   `..`, then serves
//!   `Static/Application/vs/workbench/contrib/webview/browser/pre/<Path>` from
//!   the decompressed embedded-asset cache, the embedded asset resolver, or the
//!   `ApplicationRoot` filesystem fallback with MIME and CORS/COEP/CORP
//!   headers.
//! - The `pre/` shell files are requested for every webview created; their
//!   decompressed bytes are cached per resolved path (`Embedded_Cache`) when
//!   `Dev_Active::Fn()` is false, so only the first webview pays the brotli
//!   decompression. The decompressed `Asset.bytes` are moved, not copied twice.
//! - Refuses a missing scheme prefix or path component with `400`, an empty or
//!   traversal path with `404`, and an unresolved asset with a `404` error
//!   response (mechanism: `BuildErrorResponse`).
//!
//! ## Limits
//!
//! - Does not distinguish the three known `pre/` files from other paths under
//!   `pre/`; any non-empty path without `..` is looked up.
//! - Response-build failure returns a plain `500` response without COEP/CORP
//!   headers.
//! - The filesystem fallback reads directly and treats `NotFound` as a miss: no
//!   separate `exists()`/`is_file()` stat pair runs before `read`.

/// Resolves one `vscode-webview://` request to a `pre/` shell asset response.
pub(crate) fn Fn<R:tauri::Runtime>(
	AppHandle:&tauri::AppHandle<R>,

	Request:&tauri::http::request::Request<Vec<u8>>,
) -> Response<Vec<u8>> {

	let URI = Request.uri().to_string();

	dev_log!("scheme-assets", "[LandFix:VSCodeWebview] Request: {}", URI);

	// `vscode-webview://<authority>/<path>?<query>`. We only care about
	// `<path>` - authority is per-instance noise, querystring is the
	// `id`/`parentID`/`extensionID`/etc that `index.html` reads via
	// `URLSearchParams` (we don't touch it).
	let After =
		M!(Take_Some_Or(URI.strip_prefix("vscode-webview://"), Rest, {
			return BuildErrorResponse::Fn(
				400,

				"vscode-webview scheme without prefix",
			);
		}));

	let PathStart = match After.find('/') {
		Some(Index) => Index + 1,

		None => {
			return BuildErrorResponse::Fn(
				400,

				"vscode-webview URI missing path component",
			);
		},
	};

	let PathPlusQuery = &After[PathStart..];

	// Trim the querystring + fragment - filesystem doesn't care.
	let CleanPath:&str = PathPlusQuery
		.split_once(|C:char| C == '?' || C == '#')
		.map(|(Path, _)| Path)
		.unwrap_or(PathPlusQuery);

	// Reject path-traversal attempts. The webview shell is a static
	// three-file directory; anything containing `..` or hitting
	// outside `pre/` is hostile or a bug.
	if CleanPath.is_empty() || CleanPath.contains("..") {
		return BuildErrorResponse::Fn(
			404,

			"vscode-webview path empty or traversal",
		);
	}

	let ResolvedPath = format!(
		"Static/Application/vs/workbench/contrib/webview/browser/pre/{}",

		CleanPath
	);

	dev_log!(
		"scheme-assets",

		"[LandFix:VSCodeWebview] resolve {} -> {}",

		CleanPath,

		ResolvedPath
	);

	// Try the decompressed-asset cache, then the embedded asset resolver
	// (release / packaged builds where `Sky/Target/Static/Application/` is
	// bundled into Mountain's binary). Falls through to the filesystem
	// fallback below for debug-electron-bundled, where assets ship next to
	// Mountain.
	//
	// Every webview creation requests the `pre/` shell again; caching the
	// decompressed bytes turns the repeat cost from a brotli decompression
	// into one copy into the response body. A live dev session bypasses the
	// cache (`Dev_Active::Fn`) so fresh files are read.
	let Embedded:Option<std::sync::Arc<[u8]>> =
		match super::Embedded_Cache::Get(&ResolvedPath) {
			Some(Cached) => Some(Cached),

			None => {
				match AppHandle.asset_resolver().get(ResolvedPath.clone()) {
					Some(Asset) => {
						if super::VSCodeFileSchemeHandlerInner::Dev_Active::Fn()

						{
							Some(std::sync::Arc::<[u8]>::from(Asset.bytes))
						} else {
							let Shared:std::sync::Arc<[u8]> =
								std::sync::Arc::from(Asset.bytes);

							super::Embedded_Cache::Insert(
								&ResolvedPath,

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
		let MIME = MIMEFromExtension::Fn(&ResolvedPath);

		dev_log!(
			"scheme-assets",

			"[LandFix:VSCodeWebview] serve embedded {} ({}, {} bytes)",

			ResolvedPath,

			MIME,

			Bytes.len()
		);

		return Builder::new()
			.status(200)
			.header("Content-Type", MIME)
			.header("Access-Control-Allow-Origin", "*")
			.header("Cross-Origin-Embedder-Policy", "require-corp")
			.header("Cross-Origin-Resource-Policy", "cross-origin")
			.header("Cache-Control", "no-cache")
			.body(Bytes.to_vec())
			.unwrap_or_else(|_| {
				BuildErrorResponse::Fn(500, "Failed to build response")
			});
	}

	// Filesystem fallback for dev mode. `ApplicationRoot` is set by
	// `Binary/Main/AppLifecycle.rs` to the resolved `Sky/Target/`
	// directory at startup so we can read the same `pre/` files the
	// embedded resolver would have served.

	match crate::IPC::WindServiceHandlers::Shared::Utilities::Path::ApplicationRoot::Get::Fn()

	{
		Some(Root) => {
			let FilesystemPath =
				std::path::Path::new(&Root).join(&ResolvedPath);

			// The read itself is the existence probe: a missing file is a
			// `NotFound` miss, not a separate `exists()`/`is_file()` stat pair.
			match std::fs::read(&FilesystemPath) {
				Ok(Bytes) => {
					let MIME = MIMEFromExtension::Fn(&ResolvedPath);

					dev_log!(
						"scheme-assets",

						"[LandFix:VSCodeWebview] serve filesystem {} ({}, \
						 {} bytes)",
						FilesystemPath.display(),

						MIME,

						Bytes.len()
					);

					return Builder::new()
						.status(200)
						.header("Content-Type", MIME)
						.header("Access-Control-Allow-Origin", "*")
						.header("Cross-Origin-Embedder-Policy", "require-corp")
						.header("Cross-Origin-Resource-Policy", "cross-origin")
						.header("Cache-Control", "no-cache")
						.body(Bytes)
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

						"warn: [LandFix:VSCodeWebview] Failed to read {}: {}",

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

		"warn: [LandFix:VSCodeWebview] Not found: {} (resolved: {})",

		URI,

		ResolvedPath
	);

	BuildErrorResponse::Fn(404, &format!("Not Found: {}", ResolvedPath))
}

use tauri::http::response::{Builder, Response};

use super::{super::State::Response::BuildErrorResponse, MIMEFromExtension};

use crate::dev_log;
