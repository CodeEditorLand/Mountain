//! # LibraryMountain::RPC::Cocoon::CocoonService::Window::Webview::CreateWebviewPanel: creates a webview panel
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
//! - `Fn(<Service>, <Request>) -> Result<Response<CreateWebviewPanelResponse>,
//!   Status>`: calls `CreateWebviewPanel` with empty extension, panel and
//!   content options, `Request.view_type`, `Request.title` and `{preserveFocus,
//!   viewColumn}`, then parses the returned handle as `u32` (falling back to a
//!   wrapping char-sum) and returns it.
//! - Refuses a trait failure by logging a warning, using a millisecond
//!   pseudo-handle, emitting `sky://webview/create` and returning that handle
//!   (mechanism: `match`).
//!
//! ## Limits
//!
//! - Never returns `Err`: trait and emit failures are absorbed into a fallback
//!   handle.
//! - Does not guarantee the fallback handle is unique or matches the trait's
//!   handle format.
//! - Does not pass `Request.icon_path` to the trait; it is only sent in the
//!   fallback emit.
//! - The renderer emit goes through `IPC::SkyEmit::LogSkyEmit`, which logs the
//!   outcome and counts it with a bounded failed-emit gap under
//!   `ReactorBestEffort`; the emit result is discarded with `let _ =`.

/// Creates a webview panel and returns its numeric handle.
pub async fn Fn(
	Service:&Struct,

	Request:CreateWebviewPanelRequest,
) -> Result<Response<CreateWebviewPanelResponse>, Status> {

	dev_log!(
		"cocoon",

		"[CocoonService] create_webview_panel: view_type={} title={}",

		Request.view_type,

		Request.title
	);

	let Handle = match Service
		.Environment
		.CreateWebviewPanel(
			json!({}),

			Request.view_type.clone(),

			Request.title.clone(),

			json!({ "preserveFocus": Request.preserve_focus, "viewColumn": Request.view_column }),

			json!({}),

			json!({}),
		)
		.await
	{
		Ok(H) => H,

		Err(Error) => {
			dev_log!("cocoon", "warn: [CocoonService] create_webview_panel trait failed: {}", Error);

			let Fallback = SystemTime::now()
				.duration_since(UNIX_EPOCH)
				.map(|D| D.as_millis() as u32)
				.unwrap_or(0);

			let _ = crate::IPC::SkyEmit::LogSkyEmit(
				&Service.Environment.ApplicationHandle,

				"sky://webview/create",

				json!({
					"handle": Fallback,
					"iconPath": Request.icon_path,
					"preserveFocus": Request.preserve_focus,
					"title": Request.title,
					"viewColumn": Request.view_column,
					"viewType": Request.view_type,
				}),
			);

			return Ok(Response::new(CreateWebviewPanelResponse { handle:Fallback }));
		},
	};

	Ok(Response::new(CreateWebviewPanelResponse {
		handle:Handle.parse::<u32>().unwrap_or_else(|_| {
			Handle
				.chars()
				.map(|C| C as u32)
				.fold(0u32, |Acc, Char| Acc.wrapping_add(Char))
		}),
	}))
}

use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::json;

use tonic::{Response, Status};

use Common::{Webview, Webview::Provider::Trait as _};

use Vine::Generated::{CreateWebviewPanelRequest, CreateWebviewPanelResponse};

use crate::{RPC::CocoonService::Struct, dev_log};
