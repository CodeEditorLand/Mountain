//! # Mountain::RPC::CocoonService::Window::SetWebviewHTML
//!
//! ## What this is
//!
//! Updates a webview panel's HTML through the trait so content is captured in
//! `WebviewStateDTO` and re-servable on reveal/restore.
//!
//! ## What it refuses
//!
//! - Trait failures: logged as a warning and fall back to emitting
//!   `sky://webview/set-html`; still returns `Empty`.
use serde_json::json;
use tauri::Emitter;
use tonic::{Response, Status};
use CommonLibrary::{Webview, Webview::Provider::Trait as _};
use ::Vine::Generated::{Empty, SetWebviewHtmlRequest};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:SetWebviewHtmlRequest,
) -> Result<Response<Empty>, Status> {
	dev_log!(
		"cocoon",
		"[CocoonService] set_webview_html: handle={} ({} bytes)",
		Request.handle,
		Request.html.len()
	);

	match Service
		.environment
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

			let _ = Service.environment.ApplicationHandle.emit(
				"sky://webview/set-html",
				json!({ "handle": Request.handle, "html": Request.html }),
			);
		},
	}

	Ok(Response::new(Empty {}))
}
