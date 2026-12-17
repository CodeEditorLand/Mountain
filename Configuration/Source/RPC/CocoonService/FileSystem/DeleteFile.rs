//! # Mountain::RPC::CocoonService::FileSystem::DeleteFile
//!
//! ## What this is
//!
//! Removes a file or recursively removes a directory from the request URI.
//!
//! ## What it refuses
//!
//! - A missing URI: `Status::invalid_argument`; filesystem failures:
//!   `Status::internal` with the path and error.
use tonic::{Response, Status};
use ::Vine::Generated::{DeleteFileRequest, Empty};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

pub async fn Fn(
	_Service:&CocoonServiceImpl,

	Request:DeleteFileRequest,
) -> Result<Response<Empty>, Status> {
	let Path = CocoonServiceImpl::URIToPath(Request.uri.as_ref())
		.ok_or_else(|| Status::invalid_argument("delete_file: missing URI"))?;

	dev_log!("cocoon", "[CocoonService] delete_file: {:?}", Path);

	if Path.is_dir() {
		tokio::fs::remove_dir_all(&Path).await
	} else {
		tokio::fs::remove_file(&Path).await
	}
	.map_err(|Error| {
		Status::internal(format!("delete_file: {}: {}", Path.display(), Error))
	})?;

	Ok(Response::new(Empty {}))
}
