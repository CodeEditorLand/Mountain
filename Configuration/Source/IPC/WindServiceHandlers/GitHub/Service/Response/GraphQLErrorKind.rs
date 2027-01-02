//! # LibraryMountain::IPC::WindServiceHandlers::GitHub::Service::Response::GraphQLErrorKind: choose the request error kind of a GraphQL error list

/// Chooses the request error kind of a GraphQL error list like the stock
/// `getGraphQLErrorKind`: rate-limit types, authorization types, not-found
/// types, validation types and schema codes map to their kinds, else `server`.
pub(in crate::IPC::WindServiceHandlers::GitHub::Service) fn Fn(Errors: &[Value]) -> &'static str {
	let Types: Vec<String> = Errors
		.iter()
		.filter_map(|Each| FieldText::Fn(Each, "type"))
		.map(|Each| Each.to_ascii_uppercase())
		.collect();

	let Codes: Vec<String> = Errors
		.iter()
		.filter_map(|Each| {
			Each.get("extensions")
				.and_then(|Extensions| FieldText::Fn(Extensions, "code"))
		})
		.map(|Each| Each.to_ascii_uppercase())
		.collect();

	let Has = |Wanted: &str| Types.iter().any(|Each| Each == Wanted);

	if Has("RATE_LIMIT") || Has("RATE_LIMITED") {
		return "rateLimit";
	}

	if Has("FORBIDDEN") || Has("UNAUTHORIZED") {
		return "authorization";
	}

	if Types.iter().any(|Each| Each.contains("NOT_FOUND")) {
		return "notFound";
	}

	if Types.iter().any(|Each| Each.contains("VALIDATION")) {
		return "schema";
	}

	if Codes.iter().any(|Each| {
		matches!(
			Each.as_str(),
			"UNDEFINEDFIELD" | "ARGUMENTNOTACCEPTED" | "VARIABLEMISMATCH"
		)
	}) {
		return "schema";
	}

	"server"
}

use serde_json::Value;

use super::super::Argument::FieldText;
