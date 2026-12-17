//! # Mountain::RPC::CocoonService::Window::CreateStatusBarItem
//!
//! ## What this is
//!
//! Registers a status-bar entry through the `StatusBarProvider` trait so it
//! lives in `ActiveStatusBarItems` (without it the first `SetStatusBarText`
//! rebroadcasts a fresh entry), returning the item id.
//!
//! ## What it refuses
//!
//! - Trait failures: logged as a warning and fall back to emitting
//!   `sky://statusbar/create`; still returns the response.
use serde_json::json;
use tauri::Emitter;
use tonic::{Response, Status};
use CommonLibrary::StatusBar::{DTO::Entry::Struct, Provider::Trait as _};
use ::Vine::Generated::{
	CreateStatusBarItemRequest,
	CreateStatusBarItemResponse,
};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:CreateStatusBarItemRequest,
) -> Result<Response<CreateStatusBarItemResponse>, Status> {
	dev_log!(
		"cocoon",
		"[CocoonService] create_status_bar_item: {}",
		Request.id
	);

	let Entry = Struct {
		EntryIdentifier:Request.id.clone(),

		ItemIdentifier:Request.id.clone(),

		ExtensionIdentifier:String::new(),

		Name:None,

		Text:Request.text.clone(),

		Tooltip:match Request.tooltip.is_empty() {
			true => None,

			false => Some(json!(Request.tooltip)),
		},

		HasTooltipProvider:false,

		Command:None,

		Color:None,

		BackgroundColor:None,

		IsAlignedLeft:true,

		Priority:None,

		AccessibilityInformation:None,
	};

	match Service.environment.SetStatusBarEntry(Entry).await {
		Ok(()) => {},

		Err(Error) => {
			dev_log!(
				"cocoon",
				"warn: [CocoonService] create_status_bar_item trait failed: {}",
				Error
			);

			let _ = Service.environment.ApplicationHandle.emit(
				"sky://statusbar/create",

				json!({ "id": Request.id, "text": Request.text, "tooltip": Request.tooltip }),
			);
		},
	}

	Ok(Response::new(CreateStatusBarItemResponse {
		item_id:Request.id.clone(),
	}))
}
