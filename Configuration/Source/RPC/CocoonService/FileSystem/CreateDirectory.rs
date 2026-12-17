//! # Mountain::RPC::CocoonService::FileSystem::CreateDirectory
//!
//! ## What this is
//!
//! Creates a directory and any missing parents via `tokio::fs::create_dir_all`
//! from the request URI.
//!
//! ## What it refuses
//!
//! - A missing URI: `Status::invalid_argument`; filesystem failures:
//!   `Status::internal` with the path and error.
use tonic::{Response, Status};
use ::Vine::Generated::{CreateDirectoryRequest, Empty};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

pub async fn Fn(
	_Service:&CocoonServiceImpl,

	Request:CreateDirectoryRequest,
) -> Result<Response<Empty>, Status> {
	let Path = CocoonServiceImpl::URIToPath(Request.uri.as_ref()).ok_or_else(
		|| Status::invalid_argument("create_directory: missing URI"),
	)?;

	dev_log!("cocoon", "[CocoonService] create_directory: {:?}", Path);

	tokio::fs::create_dir_all(&Path).await.map_err(|Error| {
		Status::internal(format!(
			"create_directory: {}: {}",
			Path.display(),
			Error
		))
	})?;

	Ok(Response::new(Empty {}))
}
