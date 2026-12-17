//! # Mountain::RPC::CocoonService::Window::ShowWarningMessage
//!
//! ## What this is
//!
//! Displays a warning-severity message via the `UserInterfaceProvider`
//! (`Severity::Enum::Warning`) with optional items.
//!
//! ## What it refuses
//!
//! - Nothing locally: show errors are ignored and `success: true` returned.
use tonic::{Response, Status};
use CommonLibrary::UserInterface::{DTO::Severity, Provider::Trait as _};
use ::Vine::Generated::{ShowMessageRequest, ShowMessageResponse};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:ShowMessageRequest,
) -> Result<Response<ShowMessageResponse>, Status> {
	dev_log!(
		"cocoon",
		"warn: [CocoonService] show_warning_message: {}",
		Request.message
	);

	let Items:Option<serde_json::Value> = match Request.items.is_empty() {
		true => None,

		false => Some(serde_json::json!(Request.items)),
	};

	let _ = Service
		.environment
		.ShowMessage(Severity::Enum::Warning, Request.message, Items)
		.await;

	Ok(Response::new(ShowMessageResponse { success:true }))
}
