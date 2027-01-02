//! # LibraryMountain::IPC::WindServiceHandlers::GitHub::Service::Response::RequestFailureResponse: request failure tuple with status, GraphQL errors and metadata

/// Formats one `request` error tuple carrying a status code, status text,
/// GraphQL error list and response metadata when present.
pub(in crate::IPC::WindServiceHandlers::GitHub::Service) fn Fn(
	Message: &str,

	Kind: &str,

	StatusCode: Option<u16>,

	StatusText: Option<&str>,

	GraphQLErrors: Option<&Value>,

	ResponseMetadata: Option<&Value>,
) -> Value {
	let mut Error = serde_json::Map::new();

	Error.insert(String::from("type"), json!("request"));

	Error.insert(String::from("message"), json!(Message));

	Error.insert(String::from("kind"), json!(Kind));

	if let Some(StatusCode) = StatusCode {
		Error.insert(String::from("statusCode"), json!(StatusCode));
	}

	if let Some(StatusText) = StatusText {
		Error.insert(String::from("statusText"), json!(StatusText));
	}

	if let Some(GraphQLErrors) = GraphQLErrors {
		Error.insert(String::from("graphQLErrors"), GraphQLErrors.clone());
	}

	if let Some(ResponseMetadata) = ResponseMetadata {
		Error
			.insert(String::from("responseMetadata"), ResponseMetadata.clone());
	}

	json!([{ "error": Value::Object(Error), "type": "error" }, null])
}

use serde_json::{Value, json};
