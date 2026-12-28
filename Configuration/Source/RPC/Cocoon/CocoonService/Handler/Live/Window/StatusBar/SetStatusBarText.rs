//! # LibraryMountain::RPC::Cocoon::CocoonService::Window::StatusBar::SetStatusBarText: updates status-bar text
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
//! - `Fn(<Service>, <Request>) -> Result<Response<Empty>, Status>`: re-issues
//!   `SetStatusBarEntry` with a `StatusBar::DTO::Struct` carrying
//!   `Request.item_id` and `Request.text` (other optional fields `None`), so
//!   the entry is created or updated in `ActiveStatusBarItems`, and returns
//!   `Empty`.
//! - Refuses a trait failure by logging a warning and emitting
//!   `sky://statusbar/update` with `{id, text}` instead of failing (mechanism:
//!   `match`).
//!
//! ## Limits
//!
//! - Does not preserve fields set by `CreateStatusBarItem`: tooltip, command,
//!   colour, priority and accessibility fields are reset to `None`, alignment
//!   to left and extension ID to empty.
//! - Does not report trait or emit failures to the caller: always returns `Ok`.
//! - Does not verify that the item was created first.
//! - The renderer emit goes through `IPC::SkyEmit::LogSkyEmit`, which logs the
//!   outcome and counts it with a bounded failed-emit gap under
//!   `ReactorBestEffort`; the emit result is discarded with `let _ =`.

/// Re-issues the status-bar entry for `Request.item_id` with new text.
pub async fn Fn(
	Service:&Struct,

	Request:SetStatusBarTextRequest,
) -> Result<Response<Empty>, Status> {

	dev_log!(
		"cocoon",

		"[CocoonService] set_status_bar_text: id={} text={}",

		Request.item_id,

		Request.text
	);

	match Service
		.Environment
		.SetStatusBarEntry(StatusBarStruct {
			AccessibilityInformation:None,

			BackgroundColor:None,

			Color:None,

			Command:None,

			EntryIdentifier:Request.item_id.clone(),

			ExtensionIdentifier:String::new(),

			HasTooltipProvider:false,

			IsAlignedLeft:true,

			ItemIdentifier:Request.item_id.clone(),

			Name:None,

			Priority:None,

			Text:Request.text.clone(),

			Tooltip:None,
		})
		.await
	{
		Ok(()) => {},

		Err(Error) => {
			dev_log!(
				"cocoon",

				"warn: [CocoonService] set_status_bar_text trait failed: {}",

				Error
			);

			let _ = crate::IPC::SkyEmit::LogSkyEmit(
				&Service.Environment.ApplicationHandle,

				"sky://statusbar/update",

				json!({ "id": Request.item_id, "text": Request.text }),
			);
		},
	}

	Ok(Response::new(Empty {}))
}

use serde_json::json;

use tonic::{Response, Status};

use Common::StatusBar::{DTO::Struct as StatusBarStruct, Provider::Trait as _};

use Vine::Generated::{Empty, SetStatusBarTextRequest};

use crate::{RPC::CocoonService::Struct, dev_log};
