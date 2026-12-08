use serde_json::Value;
use tonic::Response;
use ::Vine::Generated::GenericResponse;

pub async fn Fn(RequestID:u64, Params:Value) -> Response<GenericResponse> {
	let Path = Params
		.as_str()
		.or_else(|| Params.get("path").and_then(|V| V.as_str()))
		.unwrap_or("");

	match tokio::fs::read(Path).await {
		Ok(Content) => super::Ok::Fn(RequestID, &Content),

		Err(Error) => {
			super::Err::Fn(
				RequestID,
				-32000,
				format!("fs.readFile: {}", Error),
			)
		},
	}
}
