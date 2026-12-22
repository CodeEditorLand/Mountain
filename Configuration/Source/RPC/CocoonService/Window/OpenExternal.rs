//! # LibraryMountain::RPC::CocoonService::Window::OpenExternal: forwards external URI open
//!
//! ## Contract
//!
//! - `Fn(<Service>, <Request>) -> Result<Response<Empty>, Status>`: emits
//!   `sky://native/openExternal` with `{url: Request.uri}` and returns `Empty`.
//!
//! ## Limits
//!
//! - Does not report emission failures: the result is discarded.
//! - Does not validate or allow-list the URI scheme.
use serde_json::json;

use tauri::Emitter;

use tonic::{Response, Status};

use Vine::Generated::{Empty, OpenExternalRequest};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

/// Emits `sky://native/openExternal` with `Request.uri` and returns `Empty`.
pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:OpenExternalRequest,
) -> Result<Response<Empty>, Status> {

	dev_log!("cocoon", "[CocoonService] open_external: {}", Request.uri);

	let _ = Service
		.Environment
		.ApplicationHandle
		.emit("sky://native/openExternal", json!({ "url": Request.uri }));

	Ok(Response::new(Empty {}))
}
