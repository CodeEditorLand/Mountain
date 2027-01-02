//! # LibraryMountain::Vine::Server::RendererService::Tests::ErrorResponsesCarryTheJSONRPCCode: JSON-RPC error responses carry the error code and request id

#[test]
fn Error_Responses_Carry_The_JSONRPC_Code() {
	let Response_ = ErrorResponse::Fn(7, -32602, "bad".to_string(), None);

	assert_eq!(Response_.request_identifier, 7);

	assert_eq!(Response_.error.expect("error").code, -32602);

	assert!(Response_.result.is_empty());
}

use super::super::Protocol::ErrorResponse;
