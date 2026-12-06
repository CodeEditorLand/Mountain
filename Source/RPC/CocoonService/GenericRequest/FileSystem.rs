//! Generic-request file-system handlers for `process_mountain_request`.
//! Handles `fs.*` / `file:*` / `readFile` / `writeFile` / `stat` / `readdir`
//! aliases used by Cocoon's `FileSystemService` and `MountainGRPCClient`.
use std::time::UNIX_EPOCH;

use serde_json::{Value, json};
use tonic::Response;
use ::Vine::Generated::{GenericResponse, RpcError};

/// Build a successful `GenericResponse` with JSON-serialised value.
pub fn OkResponse(
	RequestID:u64,

	Value:&impl serde::Serialize,
) -> Response<GenericResponse> {
	let Bytes = serde_json::to_vec(Value).unwrap_or_default();

	Response::new(GenericResponse {
		request_identifier:RequestID,
		result:Bytes,
		error:None,
	})
}

/// Build an error `GenericResponse`.
pub fn ErrResponse(
	RequestID:u64,

	Code:i32,

	Message:String,
) -> Response<GenericResponse> {
	Response::new(GenericResponse {
		request_identifier:RequestID,
		result:Vec::new(),
		error:Some(RpcError { code:Code, message:Message, data:Vec::new() }),
	})
}

pub async fn HandleReadFile(
	RequestID:u64,

	Params:Value,
) -> Response<GenericResponse> {
	let Path = Params
		.as_str()
		.or_else(|| Params.get("path").and_then(|V| V.as_str()))
		.unwrap_or("");

	match tokio::fs::read(Path).await {
		Ok(Content) => OkResponse(RequestID, &Content),

		Err(Error) => {
			ErrResponse(RequestID, -32000, format!("fs.readFile: {}", Error))
		},
	}
}

pub async fn HandleReadFileURI(
	RequestID:u64,

	Params:Value,
) -> Response<GenericResponse> {
	let URI = Params
		.get("uri")
		.and_then(|V| V.as_str())
		.or_else(|| Params.as_str())
		.unwrap_or("")
		.replace("file://", "");

	match tokio::fs::read(&URI).await {
		Ok(Content) => OkResponse(RequestID, &Content),

		Err(Error) => {
			ErrResponse(RequestID, -32000, format!("readFile: {}", Error))
		},
	}
}

pub async fn HandleWriteFile(
	RequestID:u64,

	Params:Value,
) -> Response<GenericResponse> {
	let Path = Params.get("path").and_then(|V| V.as_str()).unwrap_or("");

	let Content:Vec<u8> = Params
		.get("content")
		.and_then(|V| V.as_array())
		.map(|A| A.iter().filter_map(|B| B.as_u64().map(|N| N as u8)).collect())
		.unwrap_or_default();

	match tokio::fs::write(Path, &Content).await {
		Ok(()) => OkResponse(RequestID, &Value::Null),

		Err(Error) => {
			ErrResponse(RequestID, -32000, format!("fs.writeFile: {}", Error))
		},
	}
}

pub async fn HandleWriteFileURI(
	RequestID:u64,

	Params:Value,
) -> Response<GenericResponse> {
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
		Ok(()) => OkResponse(RequestID, &Value::Null),

		Err(Error) => {
			ErrResponse(RequestID, -32000, format!("writeFile: {}", Error))
		},
	}
}

pub async fn HandleStat(
	RequestID:u64,

	Params:Value,
) -> Response<GenericResponse> {
	let Path = Params
		.as_str()
		.or_else(|| Params.get("path").and_then(|V| V.as_str()))
		.unwrap_or("");

	match tokio::fs::metadata(Path).await {
		Ok(Meta) => {
			let Mtime = Meta
				.modified()
				.ok()
				.and_then(|T| T.duration_since(UNIX_EPOCH).ok())
				.map(|D| D.as_millis() as u64)
				.unwrap_or(0);

			OkResponse(
				RequestID,
				&json!({
					"type": match Meta.is_dir() { true => 2, false => 1 },
					"is_file": Meta.is_file(),
					"is_directory": Meta.is_dir(),
					"size": Meta.len(),
					"mtime": Mtime,
				}),
			)
		},

		Err(Error) => {
			ErrResponse(RequestID, -32000, format!("fs.stat: {}", Error))
		},
	}
}

pub async fn HandleStatURI(
	RequestID:u64,

	Params:Value,
) -> Response<GenericResponse> {
	let URI = Params
		.get("uri")
		.and_then(|V| V.as_str())
		.or_else(|| Params.as_str())
		.unwrap_or("")
		.replace("file://", "");

	match tokio::fs::metadata(&URI).await {
		Ok(Meta) => {
			let Mtime = Meta
				.modified()
				.ok()
				.and_then(|T| T.duration_since(UNIX_EPOCH).ok())
				.map(|D| D.as_millis() as u64)
				.unwrap_or(0);

			OkResponse(
				RequestID,
				&json!({
					"type": match Meta.is_dir() { true => 2, false => 1 },
					"is_file": Meta.is_file(),
					"is_directory": Meta.is_dir(),
					"size": Meta.len(),
					"mtime": Mtime,
				}),
			)
		},

		Err(Error) => {
			ErrResponse(RequestID, -32000, format!("stat: {}", Error))
		},
	}
}

pub async fn HandleReaddir(
	RequestID:u64,

	Params:Value,
) -> Response<GenericResponse> {
	let Path = Params
		.as_str()
		.or_else(|| Params.get("path").and_then(|V| V.as_str()))
		.unwrap_or("");

	match tokio::fs::read_dir(Path).await {
		Ok(mut Entries) => {
			let mut Items:Vec<Value> = Vec::new();

			while let Ok(Some(Entry)) = Entries.next_entry().await {
				if let Some(Name) = Entry.file_name().to_str() {
					let IsDir = Entry
						.file_type()
						.await
						.map(|T| T.is_dir())
						.unwrap_or(false);

					Items.push(
						json!({ "name": Name, "type": if IsDir { 2u32 } else { 1u32 } }),
					);
				}
			}

			OkResponse(RequestID, &Items)
		},

		Err(Error) => {
			ErrResponse(RequestID, -32000, format!("fs.listDir: {}", Error))
		},
	}
}

pub async fn HandleReaddirURI(
	RequestID:u64,

	Params:Value,
) -> Response<GenericResponse> {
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
				if let Some(Name) = Entry.file_name().to_str() {
					Names.push(Name.to_string());
				}
			}

			OkResponse(RequestID, &Names)
		},

		Err(Error) => {
			ErrResponse(RequestID, -32000, format!("readdir: {}", Error))
		},
	}
}

pub async fn HandleCreateDir(
	RequestID:u64,

	Params:Value,
) -> Response<GenericResponse> {
	let Path = Params
		.as_str()
		.or_else(|| Params.get("path").and_then(|V| V.as_str()))
		.unwrap_or("");

	match tokio::fs::create_dir_all(Path).await {
		Ok(()) => OkResponse(RequestID, &Value::Null),

		Err(Error) => {
			ErrResponse(RequestID, -32000, format!("fs.createDir: {}", Error))
		},
	}
}

pub async fn HandleDelete(
	RequestID:u64,

	Params:Value,
) -> Response<GenericResponse> {
	let Path = Params
		.as_str()
		.or_else(|| Params.get("path").and_then(|V| V.as_str()))
		.unwrap_or("");

	let Result = match std::path::Path::new(Path).is_dir() {
		true => tokio::fs::remove_dir_all(Path).await,

		false => tokio::fs::remove_file(Path).await,
	};

	match Result {
		Ok(()) => OkResponse(RequestID, &Value::Null),

		Err(Error) => {
			ErrResponse(RequestID, -32000, format!("fs.delete: {}", Error))
		},
	}
}

pub async fn HandleRename(
	RequestID:u64,

	Params:Value,
) -> Response<GenericResponse> {
	let From = Params.get("from").and_then(|V| V.as_str()).unwrap_or("");

	let To = Params.get("to").and_then(|V| V.as_str()).unwrap_or("");

	match tokio::fs::rename(From, To).await {
		Ok(()) => OkResponse(RequestID, &Value::Null),

		Err(Error) => {
			ErrResponse(RequestID, -32000, format!("fs.rename: {}", Error))
		},
	}
}
