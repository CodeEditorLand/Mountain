//! Look up a single scanned extension by id and project the manifest into
//! the gRPC `ExtensionInfo` shape.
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
			display_name:M!(Texted(Value, "Name", "")).to_string(),
			version:M!(Texted(Value, "Version", "")).to_string(),
			is_active:true,
			extension_path:M!(Texted(Value, "ExtensionLocation", "")).to_string(),
		}
	});

	Ok(Response::new(GetExtensionResponse { extension:Info }))
}
