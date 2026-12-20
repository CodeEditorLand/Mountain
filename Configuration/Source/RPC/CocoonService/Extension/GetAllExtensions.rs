//! # Mountain::RPC::CocoonService::Extension::GetAllExtensions: list extensions
//!
//! ## Contract
//!
//! - `Fn(Service, Request) -> Result<Response<GetAllExtensionsResponse>,
//!   Status>`: returns every scanned extension projected into the gRPC
//!   `ExtensionInfo` shape (`id`, `display_name`, `version`, `is_active: true`,
//!   `extension_path`).
//! - `MUST` read `Identifier`, `Name`, `Version` and `ExtensionLocation` from
//!   each scanned extension value and default missing fields to the empty
//!   string.
//!
//! ## Limits
//!
//! - Does not report a `GetExtensions` failure: `unwrap_or_default()` turns it
//!   into an empty list.
//! - Does not drop null or malformed entries: each becomes an `ExtensionInfo`
//!   with empty strings and `is_active: true`.
use tonic::{Response, Status};
use Common::{ExtensionManagement, ExtensionManagement::Trait as _};
use Vine::Generated::{Empty, ExtensionInfo, GetAllExtensionsResponse};

use crate::RPC::CocoonService::CocoonServiceImpl;

/// Returns every scanned extension as `ExtensionInfo` entries.
///
/// # Errors
///
/// Never returns `Err`: provider failures are replaced by an empty list.
pub async fn Fn(
	Service:&CocoonServiceImpl,

	_Request:Empty,
) -> Result<Response<GetAllExtensionsResponse>, Status> {
	let Extensions = M!(Service.Environment.GetExtensions().await |> Default);

	let List = Extensions
		.iter()
		.map(|Value| {
			ExtensionInfo {
				display_name:M!(Value |> Key("Name") |> Texted |> Or("") |> Genic),
				extension_path:
					M!(Value |> Key("ExtensionLocation") |> Texted |> Or(""))
						.to_string(),
				id:M!(Value |> Key("Identifier") |> Texted |> Or("") |> Genic),
				is_active:true,
				version:M!(Value |> Key("Version") |> Texted |> Or("") |> Genic),
			}
		})
		.collect();

	Ok(Response::new(GetAllExtensionsResponse { extensions:List }))
}
