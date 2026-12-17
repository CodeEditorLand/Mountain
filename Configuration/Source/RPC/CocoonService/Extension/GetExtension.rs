//! # Mountain::RPC::CocoonService::Extension::GetExtension
//!
//! ## What this is
//!
//! Looks up a single scanned extension by id and projects its manifest into the
//! gRPC `ExtensionInfo` shape (`display_name`, `version`, `is_active: true`,
//! `extension_path`).
//!
//! ## What it refuses
//!
//! - Unknown id or lookup failure: returns no `extension` (`.ok().flatten()`).
use tonic::{Response, Status};
use CommonLibrary::{
	ExtensionManagement,
	ExtensionManagement::Service::Trait as _,
};
use ::Vine::Generated::{
	ExtensionInfo,
	GetExtensionRequest,
	GetExtensionResponse,
};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:GetExtensionRequest,
) -> Result<Response<GetExtensionResponse>, Status> {
	dev_log!(
		"cocoon",
		"[CocoonService] get_extension: {}",
		Request.extension_id
	);

	let Found = Service
		.environment
		.GetExtension(Request.extension_id.clone())
		.await
		.ok()
		.flatten();

	let Info = Found.map(|Value| {
		ExtensionInfo {
			id:Request.extension_id,
			display_name:M!(Value |> Key("Name") |> Texted |> Or("") |> Genic),
			version:M!(Value |> Key("Version") |> Texted |> Or("") |> Genic),
			is_active:true,
			extension_path:M!(Value |> Key("ExtensionLocation") |> Texted |> Or("") |> Genic),
		}
	});

	Ok(Response::new(GetExtensionResponse { extension:Info }))
}
