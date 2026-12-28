//! # LibraryMountain::Binary::Build::Builder::Scheme::Entry::VSCodeFileSchemeHandler: vscode-file:// entry
//!
//! ## Contract
//!
//! - `Fn(<AppHandle>, <Request>) -> Response`: resolves `vscode-file://`
//!   requests via `VSCodeFileSchemeHandlerInner::Fn`, catching panics as `500`
//!   responses.
//!
//! ## Limits
//!
//! - A caught panic returns `500` with the panic text; the process is not
//!   aborted.

/// Handles `vscode-file://` custom protocol requests.
///
/// VS Code's Electron workbench computes asset URLs as:
///   `vscode-file://vscode-app/{appRoot}/out/vs/workbench/...`
///
/// This handler maps those URLs to the embedded frontend assets
/// served from the `frontendDist` directory (`../Sky/Target`).
///
/// # URL Mapping
///
/// ```text
/// vscode-file://vscode-app/Static/Application/vs/workbench/foo.js
///                          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
///                          This path maps to Sky/Target/Static/Application/vs/workbench/foo.js
/// ```
///
/// The `Static/Application/out/` prefix that the workbench appends is stripped
/// when present, since our assets live at `Static/Application/vs/`, not under
/// `Static/Application/out/`.
///
/// # Parameters
///
/// - `AppHandle`: Tauri AppHandle for resolving the frontend dist path
/// - `Request`: The incoming request
///
/// # Returns
///
/// A response with file contents and correct MIME type, a `204` for `.map`
/// probes, a `404` when unresolved, or a `500` when a panic is caught or the
/// response cannot be built.
pub fn Fn<R:tauri::Runtime>(
	AppHandle:&tauri::AppHandle<R>,

	Request:&tauri::http::request::Request<Vec<u8>>,
) -> Response<Vec<u8>> {

	// The scheme handler runs inside the wkwebview URL loading code
	// (Objective-C FFI). A panic here crosses an `extern "C"` boundary
	// that cannot unwind - the process aborts immediately. Catch the
	// panic so a bad mmap or MIME bug returns a 500 instead of taking
	// the whole editor down.
	let Result = catch_unwind(AssertUnwindSafe(|| {
		super::super::VSCodeFileSchemeHandlerInner::Fn(AppHandle, Request)
	}));

	M!(Take_Ok(Result, Response, Panic, {
		let Info = match Panic.downcast_ref::<&str>() {
			Some(Text) => Text.to_string(),

			_ => {
				match Panic.downcast_ref::<String>() {
					Some(Text) => Text.clone(),

					_ => "unknown panic".to_string(),
				}
			},
		};

		dev_log!(
			"lifecycle",

			"error: [LandFix:VSCodeFile] caught panic in scheme handler: {}",

			Info
		);

		super::super::super::State::Response::BuildErrorResponse::Fn(
			500,

			&format!("Internal Server Error (caught panic: {})", Info),
		)
	}))
}

use std::panic::{AssertUnwindSafe, catch_unwind};

use tauri::http::response::Response;

use crate::dev_log;
