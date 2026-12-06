use serde_json::Value;
use tonic::Response;
use ::Vine::Generated::GenericResponse;

pub async fn Fn(RequestID:u64, Params:Value) -> Response<GenericResponse> {
	let URI = Params
		.get("uri")
		.and_then(|V| V.as_str())
		.unwrap_or("")
		.replace("file://", "");

	let Content:Vec<u8> = Params
		.get("content")
		.and_then(|V| V.as_array())
		.map(|A| A.iter().filter_map(|B| B.as_u64().map(|N| N as u8)).collect())
		.unwrap_or_default();

	match tokio::fs::write(&URI, &Content).await {
		Ok(()) => super::OkResponse(RequestID, &Value::Null),

		Err(Error) => {
			super::ErrResponse(
				RequestID,
				-32000,
				format!("writeFile: {}", Error),
			)
		},
	}
}
