//! Return every scanned extension projected into the gRPC `ExtensionInfo`
//! shape.
use tonic::{Response, Status};
use CommonLibrary::{
	ExtensionManagement,
	ExtensionManagement::Service::Trait as _,
};
use ::Vine::Generated::{Empty, ExtensionInfo, GetAllExtensionsResponse};

use crate::RPC::CocoonService::CocoonServiceImpl;

pub async fn Fn(
	Service:&CocoonServiceImpl,

	_Request:Empty,
) -> Result<Response<GetAllExtensionsResponse>, Status> {
	let Extensions = M!(Service.environment.GetExtensions().await |> Default);

	let List = Extensions
		.iter()
		.map(|Value| {
			ExtensionInfo {
				id:M!(Texted(Value, "Identifier", "")).to_string(),
				display_name:M!(Texted(Value, "Name", "")).to_string(),
				version:M!(Texted(Value, "Version", "")).to_string(),
				is_active:true,
				extension_path:M!(Texted(Value, "ExtensionLocation", ""))
					.to_string(),
			}
		})
		.collect();

	Ok(Response::new(GetAllExtensionsResponse { extensions:List }))
}
