//! # Mountain::RPC::CocoonService::FileSystem::ReadFile
//!
//! ## What this is
//!
//! Reads a file from disk and returns its bytes, always tagged `utf-8` (the
//! encoding negotiation lives in Cocoon).
//!
//! ## What it refuses
//!
//! - Missing or empty URI: `Status::invalid_argument`; read failure:
//!   `Status::not_found` with `"read_file: <path>: <error>"`.
use tonic::{Response, Status};
use ::Vine::Generated::{ReadFileRequest, ReadFileResponse};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

pub async fn Fn(
	_Service:&CocoonServiceImpl,

	Request:ReadFileRequest,
) -> Result<Response<ReadFileResponse>, Status> {
	let Path = CocoonServiceImpl::URIToPath(Request.uri.as_ref()).ok_or_else(
		|| Status::invalid_argument("read_file: missing or empty URI"),
	)?;

	dev_log!("cocoon", "[CocoonService] Reading file: {:?}", Path);

	let Content = tokio::fs::read(&Path).await.map_err(|Error| {
		dev_log!(
			"cocoon",
			"warn: [CocoonService] read_file failed for {:?}: {}",
			Path,
			Error
		);

		Status::not_found(format!("read_file: {}: {}", Path.display(), Error))
	})?;

	Ok(Response::new(ReadFileResponse {
		content:Content,
		encoding:"utf-8".to_string(),
	}))
}
