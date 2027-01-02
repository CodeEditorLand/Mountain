//! # LibraryMountain::IPC::WindServiceHandlers::GitHub::Service::Test::GraphQLErrorsDecodeWithTheStockKinds: GraphQL errors decode into stock error kinds and joined messages

#[test]
fn GraphQL_Errors_Decode_With_The_Stock_Kinds() {
	assert_eq!(
		GraphQLErrorKind::Fn(&[json!({ "type": "RATE_LIMITED" })]),
		"rateLimit"
	);

	assert_eq!(
		GraphQLErrorKind::Fn(&[json!({ "type": "FORBIDDEN" })]),
		"authorization"
	);

	assert_eq!(
		GraphQLErrorKind::Fn(&[json!({ "type": "NOT_FOUND" })]),
		"notFound"
	);

	assert_eq!(
		GraphQLErrorKind::Fn(&[
			json!({ "extensions": { "code": "VARIABLEMISMATCH" } })
		]),
		"schema"
	);

	assert_eq!(GraphQLErrorKind::Fn(&[json!({ "message": "boom" })]), "server");

	let Body = json!({
		"data": null,
		"errors": [{ "message": "first", "type": "FORBIDDEN" }, { "message": "second" }],
	})
	.to_string();

	let (Message, Kind, Errors) =
		GraphQLErrorsOf::Fn(&Body).expect("errors decoded");

	assert_eq!(Kind, "authorization");

	assert_eq!(Message, "GitHub GraphQL request failed: first; second");

	assert_eq!(Errors.as_array().map(Vec::len), Some(2));

	assert!(
		GraphQLErrorsOf::Fn(&json!({ "data": { "x": 1 } }).to_string())
			.is_none()
	);

	assert!(GraphQLErrorsOf::Fn("not json").is_none());
}

use serde_json::json;

use super::super::Response::{GraphQLErrorKind, GraphQLErrorsOf};
