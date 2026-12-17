//! # Mountain::RPC::CocoonService::Initialization::InitialHandshake
//!
//! ## What this is
//!
//! Cocoon → Mountain ready ping with no payload; Mountain replies with the
//! init-extension-host data via `InitExtensionHost::Fn`.
//!
//! ## What it refuses
//!
//! - Nothing locally: always replies with `Empty`.
use tonic::{Response, Status};
use ::Vine::Generated::Empty;

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

pub async fn Fn(
	_Service:&CocoonServiceImpl,

	_Request:Empty,
) -> Result<Response<Empty>, Status> {
	dev_log!(
		"cocoon",
		"[CocoonService] Initial handshake received from Cocoon"
	);

	Ok(Response::new(Empty {}))
}
