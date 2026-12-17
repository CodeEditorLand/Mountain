//! # Mountain::RPC::CocoonService::Window::ShowErrorMessage
//!
//! ## What this is
//!
//! Displays an error-severity message via the `UserInterfaceProvider`
//! (`Severity::Enum::Error`) with optional items.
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
		"error: [CocoonService] show_error_message: {}",
		Request.message
	);

	let Items:Option<serde_json::Value> = match Request.items.is_empty() {
		true => None,

		false => Some(serde_json::json!(Request.items)),
	};

	let _ = Service
		.environment
		.ShowMessage(Severity::Enum::Error, Request.message, Items)
		.await;

	Ok(Response::new(ShowMessageResponse { success:true }))
}
