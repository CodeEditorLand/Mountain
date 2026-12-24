//! # LibraryMountain::Vine::Server::MountainVinegRPCService::MountainVinegRPCService::Response::CreateErrorResponse: error response
//!
//! ## Contract
//!
//! - `CreateErrorResponse(RequestIdentifier, code, message, data) ->
//!   GenericResponse`: creates a JSON-RPC compliant error response.
//!
//! ## Limits
//!
//! - `data` defaults to an empty byte vector; result is empty.

use Vine::Generated::{GenericResponse, RpcError as RPCError};

use super::super::Struct;

impl Struct {

	/// Creates a JSON-RPC compliant error response.
	pub(in super::super) fn CreateErrorResponse(
		RequestIdentifier:u64,

		code:i32,

		message:String,

		data:Option<Vec<u8>>,
	) -> GenericResponse {
		GenericResponse {
			error:Some(RPCError { code, data:M!(data |> Default), message }),

			request_identifier:RequestIdentifier,

			result:vec![],
		}
	}
}
