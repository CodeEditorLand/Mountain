use serde_json::Value;
use tonic::Response;
use ::Vine::Generated::GenericResponse;

pub async fn Fn(RequestID:u64, Params:Value) -> Response<GenericResponse> {
	let Path = Params
		.as_str()
		.or_else(|| Params.get("path").and_then(|V| V.as_str()))
		.unwrap_or("");

	let Result = match std::path::Path::new(Path).is_dir() {
		true => tokio::fs::remove_dir_all(Path).await,

		false => tokio::fs::remove_file(Path).await,
	};

	match Result {
		Ok(()) => super::OkResponse(RequestID, &Value::Null),

		Err(Error) => {
			super::ErrResponse(
				RequestID,
				-32000,
				format!("fs.delete: {}", Error),
			)
		},
	}
}
