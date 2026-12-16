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

use FactoryMacro::T;
use serde_json::Value;
use tonic::Response;
use ::Vine::Generated::GenericResponse;

pub async fn Fn(RequestID:u64, Params:Value) -> Response<GenericResponse> {
	let Path = Params.get("path").and_then(|V| V.as_str()).unwrap_or("");

	let Content:Vec<u8> = T!(Params
		.get("content")
		.and_then(|V| V.as_array())
		.map(|A| A.iter().filter_map(|B| B.as_u64().map(|N| N as u8)).collect())
		|> Default);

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
