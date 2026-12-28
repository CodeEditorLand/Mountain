//! # LibraryMountain::RPC::Cocoon::CocoonService::Window::Webview::SetWebviewHTML: sets webview HTML
//!
//! ## Legacy
//!
//! - Unreachable typed gRPC handler: `CocoonService` in `Vine.proto` exposes
//!   only the four generic RPCs (`ProcessMountainRequest`,
//!   `SendMountainNotification`, `CancelOperation` and
//!   `OpenChannelFromMountain`) and `CocoonService.rs` implements only those,
//!   so no live path calls this module. Retained as legacy reference until
//!   removal; its `sky://` emit is excluded from `SkyChannels.ts` `EmittedFrom`
//!   because `Derive::SkyChannel::Extract` skips `//! ## Legacy` modules.
//!
//! ## Contract
//!
//! - `Fn(<Service>, <Request>) -> Result<Response<Empty>, Status>`: calls
//!   `SetWebviewHTML(Request.handle.to_string(), Request.html.clone())` and
//!   returns `Empty`.
//! - Refuses a trait failure by logging a warning and emitting
//!   `sky://webview/set-html` with `{handle, html}` instead of failing
//!   (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not report trait or emit failures to the caller: always returns `Ok`.
//! - Does not validate the HTML or check that the handle exists.
//! - The renderer emit goes through `IPC::SkyEmit::LogSkyEmit`, which logs the
//!   outcome and counts it with a bounded failed-emit gap under
//!   `ReactorBestEffort`; the emit result is discarded with `let _ =`.

/// Sets the HTML content of the webview panel identified by `Request.handle`.
pub async fn Fn(
	Service:&Struct,

	Request:SetWebviewHTMLRequest,
) -> Result<Response<Empty>, Status> {

	dev_log!(
		"cocoon",

		"[CocoonService] set_webview_html: handle={} ({} bytes)",

		Request.handle,

		Request.html.len()
	);

	match Service
		.Environment
		.SetWebviewHTML(Request.handle.to_string(), Request.html.clone())
		.await
	{
		Ok(()) => {},

		Err(Error) => {
			dev_log!(
				"cocoon",

				"warn: [CocoonService] set_webview_html trait failed: {}",

				Error
			);

			let _ = crate::IPC::SkyEmit::LogSkyEmit(
				&Service.Environment.ApplicationHandle,

				"sky://webview/set-html",

				json!({ "handle": Request.handle, "html": Request.html }),
			);
		},
	}

	Ok(Response::new(Empty {}))
}

use serde_json::json;

use tonic::{Response, Status};

use Common::{Webview, Webview::Provider::Trait as _};

use Vine::Generated::{Empty, SetWebviewHTMLRequest};

use crate::{RPC::CocoonService::Struct, dev_log};
