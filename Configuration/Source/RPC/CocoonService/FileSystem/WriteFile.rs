//! # Mountain::RPC::CocoonService::FileSystem::WriteFile
//!
//! ## What this is
//!
//! Writes bytes to disk, creating any missing parent directories first.
//!
//! ## What it refuses
//!
//! - Missing/empty URI: `Status::invalid_argument`; directory or write
//!   failures: `Status::internal` with `"write_file: …"`.
use tonic::{Response, Status};
use ::Vine::Generated::{Empty, WriteFileRequest};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

pub async fn Fn(
	_Service:&CocoonServiceImpl,

	Request:WriteFileRequest,
) -> Result<Response<Empty>, Status> {
	let Path = CocoonServiceImpl::URIToPath(Request.uri.as_ref()).ok_or_else(
		|| Status::invalid_argument("write_file: missing or empty URI"),
	)?;

	dev_log!(
		"cocoon",
		"[CocoonService] Writing file: {:?} ({} bytes)",
		Path,
		Request.content.len()
	);

	match Path.parent() {
		Some(Parent) => {
			if !Parent.as_os_str().is_empty() {
				tokio::fs::create_dir_all(Parent).await.map_err(|Error| {
					Status::internal(format!(
						"write_file: create_dir_all {:?}: {}",
						Parent, Error
					))
				})?;
			}
		},

		None => {},
	}

	tokio::fs::write(&Path, &Request.content).await.map_err(|Error| {
		dev_log!(
			"cocoon",
			"warn: [CocoonService] write_file failed for {:?}: {}",
			Path,
			Error
		);

		Status::internal(format!("write_file: {}: {}", Path.display(), Error))
	})?;

	Ok(Response::new(Empty {}))
}
