//! Generic-request file-system handlers.
//! `OkResponse`/`ErrResponse` are shared helpers available to sibling modules.

use serde_json::Value;
use tonic::Response;
use ::Vine::Generated::{GenericResponse, RpcError};

pub(super) fn OkResponse(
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

pub(super) fn ErrResponse(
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

pub mod CreateDir;

pub mod Delete;

pub mod ReadFile;

pub mod ReadFileURI;

pub mod Readdir;

pub mod ReaddirURI;

pub mod Rename;

pub mod Stat;

pub mod StatURI;

pub mod WriteFile;

pub mod WriteFileURI;
