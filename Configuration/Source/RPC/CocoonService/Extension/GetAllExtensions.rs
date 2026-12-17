//! # Mountain::RPC::CocoonService::Extension::GetAllExtensions
//!
//! ## What this is
//!
//! Returns every scanned extension projected into the gRPC `ExtensionInfo`
//! shape (`id`, `display_name`, `version`, `is_active: true`,
//! `extension_path`).
//!
//! ## What it refuses
//!
//! - Nothing locally: missing fields default to empty strings.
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
				id:M!(Value |> Key("Identifier") |> Texted |> Or("") |> Genic),
				display_name:M!(Value |> Key("Name") |> Texted |> Or("") |> Genic),
				version:M!(Value |> Key("Version") |> Texted |> Or("") |> Genic),
				is_active:true,
				extension_path:
					M!(Value |> Key("ExtensionLocation") |> Texted |> Or(""))
						.to_string(),
			}
		})
		.collect();

	Ok(Response::new(GetAllExtensionsResponse { extensions:List }))
}
