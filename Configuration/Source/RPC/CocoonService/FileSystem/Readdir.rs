//! # Mountain::RPC::CocoonService::FileSystem::Readdir
//!
//! ## What this is
//!
//! Enumerates the entries of a directory by name, skipping non-UTF-8 names.
//!
//! ## What it refuses
//!
//! - Missing/empty URI: `Status::invalid_argument`; read failure:
//!   `Status::not_found` with `"readdir: <path>: <error>"`.
use tonic::{Response, Status};
use ::Vine::Generated::{ReaddirRequest, ReaddirResponse};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

pub async fn Fn(
	_Service:&CocoonServiceImpl,

	Request:ReaddirRequest,
) -> Result<Response<ReaddirResponse>, Status> {
	let Path = CocoonServiceImpl::URIToPath(Request.uri.as_ref()).ok_or_else(
		|| Status::invalid_argument("readdir: missing or empty URI"),
	)?;

	dev_log!("cocoon", "[CocoonService] Readdir: {:?}", Path);

	let mut ReadDir = tokio::fs::read_dir(&Path).await.map_err(|Error| {
		dev_log!(
			"cocoon",
			"warn: [CocoonService] readdir failed for {:?}: {}",
			Path,
			Error
		);

		Status::not_found(format!("readdir: {}: {}", Path.display(), Error))
	})?;

	let mut Entries = Vec::new();

	while let Ok(Some(Entry)) = ReadDir.next_entry().await {
		match Entry.file_name().to_str() {
			Some(Name) => {
				Entries.push(Name.to_string());
			},

			None => {},
		}
	}

	Ok(Response::new(ReaddirResponse { entries:Entries }))
}
