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

	match tokio::fs::read_dir(&URI).await {
		Ok(mut Entries) => {
			let mut Names:Vec<String> = Vec::new();

			while let Ok(Some(Entry)) = Entries.next_entry().await {
				match Entry.file_name().to_str() {
					Some(Name) => Names.push(Name.to_string()),

					None => {},
				}
			}

			super::OkResponse(RequestID, &Names)
		},

		Err(Error) => {
			super::ErrResponse(RequestID, -32000, format!("readdir: {}", Error))
		},
	}
}
