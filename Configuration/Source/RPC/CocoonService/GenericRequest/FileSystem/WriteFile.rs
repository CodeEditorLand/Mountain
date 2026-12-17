//! # GenericRequest::FileSystem::WriteFile: write a file by path
//!
//! ## What this is
//!
//! Writes the byte array in `content` to the file named by `path`.
//!
//! ## What it refuses
//!
//! - A partial write reported as success: any error from `fs::write` becomes
//!   JSON-RPC error -32000, so a caller never sees success for a file that was
//!   only partly written.

use serde_json::Value;
use tonic::Response;
use ::Vine::Generated::GenericResponse;

pub async fn Fn(RequestID:u64, Params:Value) -> Response<GenericResponse> {
	let Path = M!(Path_Value(Params));

	let Content:Vec<u8> = M!(Bytes(Params, "content"));

	match tokio::fs::write(Path, &Content).await {
		Ok(()) => super::Ok::Fn(RequestID, &Value::Null),

		Err(Error) => {
			super::Err::Fn(
				RequestID,
				-32000,
				format!("fs.writeFile: {}", Error),
			)
		},
	}
}
