//! # Mountain::RPC::CocoonService::FileSystem::CopyFile
//!
//! ## What this is
//!
//! Copies a file, creating any missing target parents first.
//!
//! ## What it refuses
//!
//! - Missing source/target URI: `Status::invalid_argument`; directory or copy
//!   failures: `Status::internal` with `"copy_file: …"`.
use tonic::{Response, Status};
use ::Vine::Generated::{CopyFileRequest, Empty};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

pub async fn Fn(
	_Service:&CocoonServiceImpl,

	Request:CopyFileRequest,
) -> Result<Response<Empty>, Status> {
	let SourcePath = CocoonServiceImpl::URIToPath(Request.source.as_ref())
		.ok_or_else(|| {
			Status::invalid_argument("copy_file: missing source URI")
		})?;

	let DestinationPath = CocoonServiceImpl::URIToPath(Request.target.as_ref())
		.ok_or_else(|| {
			Status::invalid_argument("copy_file: missing target URI")
		})?;

	dev_log!(
		"cocoon",
		"[CocoonService] copy_file: {:?} → {:?}",
		SourcePath,
		DestinationPath
	);

	match DestinationPath.parent() {
		Some(Parent) => {
			if !Parent.as_os_str().is_empty() {
				tokio::fs::create_dir_all(Parent).await.map_err(|Error| {
					Status::internal(format!(
						"copy_file: create_dir_all failed: {}",
						Error
					))
				})?;
			}
		},

		None => {},
	}

	tokio::fs::copy(&SourcePath, &DestinationPath).await.map_err(|Error| {
		Status::internal(format!(
			"copy_file: {}: {}",
			SourcePath.display(),
			Error
		))
	})?;

	Ok(Response::new(Empty {}))
}
