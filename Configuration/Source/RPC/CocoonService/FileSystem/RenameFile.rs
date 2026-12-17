//! # Mountain::RPC::CocoonService::FileSystem::RenameFile
//!
//! ## What this is
//!
//! Renames a file or directory, creating any missing target parents first.
//!
//! ## What it refuses
//!
//! - Missing source/target URI: `Status::invalid_argument`; directory or rename
//!   failures: `Status::internal` with `"rename_file: …"`.
use tonic::{Response, Status};
use ::Vine::Generated::{Empty, RenameFileRequest};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

pub async fn Fn(
	_Service:&CocoonServiceImpl,

	Request:RenameFileRequest,
) -> Result<Response<Empty>, Status> {
	let OldPath = CocoonServiceImpl::URIToPath(Request.source.as_ref())
		.ok_or_else(|| {
			Status::invalid_argument("rename_file: missing source URI")
		})?;

	let NewPath = CocoonServiceImpl::URIToPath(Request.target.as_ref())
		.ok_or_else(|| {
			Status::invalid_argument("rename_file: missing target URI")
		})?;

	dev_log!(
		"cocoon",
		"[CocoonService] rename_file: {:?} → {:?}",
		OldPath,
		NewPath
	);

	match NewPath.parent() {
		Some(Parent) => {
			if !Parent.as_os_str().is_empty() {
				tokio::fs::create_dir_all(Parent).await.map_err(|Error| {
					Status::internal(format!(
						"rename_file: create_dir_all failed: {}",
						Error
					))
				})?;
			}
		},

		None => {},
	}

	tokio::fs::rename(&OldPath, &NewPath).await.map_err(|Error| {
		Status::internal(format!(
			"rename_file: {}: {}",
			OldPath.display(),
			Error
		))
	})?;

	Ok(Response::new(Empty {}))
}
