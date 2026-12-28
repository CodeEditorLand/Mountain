//! # LibraryMountain::RPC::Cocoon::CocoonService::Window::StatusBar::CreateStatusBarItem: creates a status-bar item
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
//! - `Fn(<Service>, <Request>) -> Result<Response<CreateStatusBarItemResponse>,
//!   Status>`: builds a `StatusBar::DTO::Struct` from `Request.id`, `text` and
//!   `tooltip` (empty tooltip becomes `None`), calls `SetStatusBarEntry` and
//!   returns `item_id: Request.id`.
//! - Refuses a trait failure by logging a warning and emitting
//!   `sky://statusbar/create` with `{id, text, tooltip}` instead of failing
//!   (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not report trait or emit failures to the caller: always returns `Ok`.
//! - Sets `IsAlignedLeft` true and leaves colour, command, priority and
//!   accessibility fields `None`.
//! - The renderer emit goes through `IPC::SkyEmit::LogSkyEmit`, which logs the
//!   outcome and counts it with a bounded failed-emit gap under
//!   `ReactorBestEffort`; the emit result is discarded with `let _ =`.

/// Registers a status-bar entry and returns its ID as `item_id`.
pub async fn Fn(
	Service:&Struct,

	Request:CreateStatusBarItemRequest,
) -> Result<Response<CreateStatusBarItemResponse>, Status> {

	dev_log!(
		"cocoon",

		"[CocoonService] create_status_bar_item: {}",

		Request.id
	);

	match Service
		.Environment
		.SetStatusBarEntry(StatusBarStruct {
			AccessibilityInformation:None,

			BackgroundColor:None,

			Color:None,

			Command:None,

			EntryIdentifier:Request.id.clone(),

			ExtensionIdentifier:String::new(),

			HasTooltipProvider:false,

			IsAlignedLeft:true,

			ItemIdentifier:Request.id.clone(),

			Name:None,

			Priority:None,

			Text:Request.text.clone(),

			Tooltip:match Request.tooltip.is_empty() {
				true => None,

				false => Some(json!(Request.tooltip)),
			},
		})
		.await
	{
		Ok(()) => {},

		Err(Error) => {
			dev_log!(
				"cocoon",

				"warn: [CocoonService] create_status_bar_item trait failed: {}",

				Error
			);

			let _ = crate::IPC::SkyEmit::LogSkyEmit(
				&Service.Environment.ApplicationHandle,

				"sky://statusbar/create",

				json!({ "id": Request.id, "text": Request.text, "tooltip": Request.tooltip }),
			);
		},
	}

	Ok(Response::new(CreateStatusBarItemResponse {
		item_id:Request.id.clone(),
	}))
}

use serde_json::json;

use tonic::{Response, Status};

use Common::StatusBar::{DTO::Struct as StatusBarStruct, Provider::Trait as _};

use Vine::Generated::{
	CreateStatusBarItemRequest,
	CreateStatusBarItemResponse,
};

use crate::{RPC::CocoonService::Struct, dev_log};
