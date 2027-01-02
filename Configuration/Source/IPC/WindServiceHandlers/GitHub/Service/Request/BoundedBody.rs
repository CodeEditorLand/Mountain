//! # LibraryMountain::IPC::WindServiceHandlers::GitHub::Service::Request::BoundedBody: read a response body up to the byte limit

/// Reads a response body up to `Maximum` bytes; a larger body is reported as
/// `None` so the caller answers `responseTooLarge` instead of a truncated body.
pub(in crate::IPC::WindServiceHandlers::GitHub::Service) async fn Fn(
	Response: reqwest::Response,

	Maximum: u64,
) -> Result<Option<String>, String> {
	let mut Buffer: Vec<u8> = Vec::new();

	let mut Response = Response;

	loop {
		match Response.chunk().await {
			Ok(Some(Chunk)) => {
				if Buffer.len() as u64 + Chunk.len() as u64 > Maximum {
					return Ok(None);
				}

				Buffer.extend_from_slice(&Chunk);
			},

			Ok(None) => break,

			Err(Error) => return Err(Error.to_string()),
		}
	}

	String::from_utf8(Buffer)
		.map(Some)
		.map_err(|_| String::from("GitHub response body is not valid UTF-8"))
}
