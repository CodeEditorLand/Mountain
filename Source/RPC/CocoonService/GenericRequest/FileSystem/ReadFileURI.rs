use serde_json::Value;
use tonic::Response;
use ::Vine::Generated::GenericResponse;

pub async fn Fn(RequestID:u64, Params:Value) -> Response<GenericResponse> {
	let URI = Params
		.get("uri")
		.and_then(|V| V.as_str())
		.or_else(|| Params.as_str())
		.unwrap_or("")
		.replace("file://", "");

	match tokio::fs::read(&URI).await {
		Ok(Content) => super::OkResponse(RequestID, &Content),

		Err(Error) => {
			super::ErrResponse(
				RequestID,
				-32000,
				format!("readFile: {}", Error),
			)
		},
	}
}
