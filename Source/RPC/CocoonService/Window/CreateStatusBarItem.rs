//! Register a status-bar entry through the `StatusBarProvider` trait so
//! the entry lives in
//! `ApplicationState::Feature::Markers::ActiveStatusBarItems`. Without this
//! registration the workbench has no memory of the entry and
//! the first `SetStatusBarText::Fn` call rebroadcasts a fresh entry
//! (state leak). Falls back to a direct Sky emit on trait failure.
use serde_json::json;
use tauri::Emitter;
use tonic::{Response, Status};
use CommonLibrary::StatusBar::{
	DTO::StatusBarEntryDTO::StatusBarEntryDTO,
	StatusBarProvider::StatusBarProvider,
};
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

	let Entry = StatusBarEntryDTO {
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
