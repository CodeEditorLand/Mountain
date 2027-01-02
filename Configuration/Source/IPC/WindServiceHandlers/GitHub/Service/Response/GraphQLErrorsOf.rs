//! # LibraryMountain::IPC::WindServiceHandlers::GitHub::Service::Response::GraphQLErrorsOf: decode the non-empty errors array of a GraphQL response body

/// Reads the non-empty `errors` array of a GraphQL response body, with the
/// upstream `GitHub GraphQL request failed: ...` message and the chosen kind.
pub(in crate::IPC::WindServiceHandlers::GitHub::Service) fn Fn(Body: &str) -> Option<(String, &'static str, Value)> {
	let Ok(Parsed) = serde_json::from_str::<Value>(Body) else {
		return None;
	};

	let Errors: Vec<Value> = Parsed
		.get("errors")?
		.as_array()?
		.iter()
		.filter(|Each| Each.is_object())
		.cloned()
		.collect();

	if Errors.is_empty() {
		return None;
	}

	let Summary = Errors
		.iter()
		.map(|Each| {
			FieldText::Fn(Each, "message")
				.or_else(|| FieldText::Fn(Each, "type"))
				.unwrap_or("unknown error")
		})
		.collect::<Vec<&str>>()
		.join("; ");

	Some((
		format!("GitHub GraphQL request failed: {Summary}"),
		GraphQLErrorKind::Fn(&Errors),
		Value::Array(Errors),
	))
}

use serde_json::Value;

use super::GraphQLErrorKind;
use super::super::Argument::FieldText;
