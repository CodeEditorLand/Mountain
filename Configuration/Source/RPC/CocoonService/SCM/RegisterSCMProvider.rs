//! # Mountain::RPC::CocoonService::SCM::RegisterSCMProvider
//!
//! ## What this is
//!
//! Registers a Cocoon SCM provider in `ApplicationState` (×31 hash of `scm_id`,
//! type `SourceControl`) and routes it through `CreateSourceControl` so SCM
//! state is materialised for Sky's view.
//!
//! ## What it refuses
//!
//! - Trait failures: logged as a warning and fall back to emitting
//!   `sky://scm/register`; still returns `Empty`.
use serde_json::json;
use tauri::Emitter;
use tonic::{Response, Status};
use CommonLibrary::{
	LanguageFeature::DTO::ProviderType,
	SourceControlManagement::Provider::Trait,
};
use ::Vine::Generated::{Empty, RegisterScmProviderRequest};

use crate::{
	ApplicationState::DTO::ProviderRegistrationDTO::ProviderRegistrationDTO,
	RPC::CocoonService::CocoonServiceImpl,
	dev_log,
};

pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:RegisterScmProviderRequest,
) -> Result<Response<Empty>, Status> {
	dev_log!(
		"cocoon",
		"[CocoonService] Registering SCM provider: {}",
		Request.scm_id
	);

	let Handle = Request
		.scm_id
		.as_bytes()
		.iter()
		.fold(0u32, |Acc, B| Acc.wrapping_mul(31).wrapping_add(*B as u32));

	let DTO = ProviderRegistrationDTO {
		Handle,

		ProviderType:ProviderType::Enum::SourceControl,

		Selector:json!([{ "scmId": Request.scm_id }]),

		SideCarIdentifier:"cocoon-main".to_string(),

		ExtensionIdentifier:json!(Request.extension_id),

		Options:Some(json!({ "scmId": Request.scm_id })),
	};

	Service
		.environment
		.ApplicationState
		.Extension
		.ProviderRegistration
		.RegisterProvider(Handle, DTO);

	let CreateData = json!({
		"handle": Handle,
		"id": Request.scm_id,
		"label": Request.scm_id,
		"rootUri": null,
		"extensionId": Request.extension_id,
	});

	match Service.environment.CreateSourceControl(CreateData).await {
		Ok(_) => {},

		Err(Error) => {
			dev_log!(
				"cocoon",
				"warn: [CocoonService] CreateSourceControl trait failed ({}); \
				 falling back to Sky emit",
				Error
			);

			let _ = Service.environment.ApplicationHandle.emit(
				"sky://scm/register",
				json!({ "scmId": Request.scm_id, "extensionId": Request.extension_id }),
			);
		},
	}

	Ok(Response::new(Empty {}))
}
