//! # LibraryMountain::Binary::Build::Builder::Scheme::Entry::VSCodeWebviewSchemeHandler: vscode-webview:// entry
//!
//! ## Contract
//!
//! - `Fn(<AppHandle>, <Request>) -> Response`: resolves `vscode-webview://`
//!   requests via `VSCodeWebviewSchemeHandlerInner::Fn`, catching panics as
//!   `500` responses.
//!
//! ## Limits
//!
//! - A caught panic returns `500` with the panic text; the process is not
//!   aborted.

/// Custom URI scheme handler for `vscode-webview://` requests.
///
/// Delegates to `VSCodeWebviewSchemeHandlerInner::Fn`, catching panics and
/// returning a 500 response. The inner handler strips the per-instance
/// authority, query and fragment, rejects paths containing `..`, and serves
/// files under `vs/workbench/contrib/webview/browser/pre/` from the embedded
/// asset resolver or the dev filesystem root.
///
/// # Returns
///
/// A response with permissive CORS headers: `200` with file bytes and MIME
/// when found, `400` for a missing prefix or path, `404` for an empty or
/// traversal path or an unresolved asset, or `500` on a caught panic or
/// response-build failure.
pub fn Fn<R:tauri::Runtime>(
	AppHandle:&tauri::AppHandle<R>,

	Request:&tauri::http::request::Request<Vec<u8>>,
) -> Response<Vec<u8>> {

	let Result = catch_unwind(AssertUnwindSafe(|| {
		super::super::VSCodeWebviewSchemeHandlerInner::Fn(AppHandle, Request)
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

			"error: [LandFix:VSCodeWebview] caught panic in scheme handler: {}",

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
