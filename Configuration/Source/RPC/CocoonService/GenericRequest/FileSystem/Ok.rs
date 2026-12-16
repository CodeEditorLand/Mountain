//! # FileSystem::Ok: a successful generic response
//!
//! ## What this is
//!
//! Serialises a value into a `GenericResponse` with no error, for any handler
//! that succeeded.
//!
//! ## What it refuses
//!
//! - A failed serialisation surfacing as an error frame: an unserialisable
//!   value yields an empty body, so the caller sees a success with no payload
//!   rather than a spurious RPC error.

use FactoryMacro::T;
use serde_json::Value;
use tonic::Response;
use ::Vine::Generated::GenericResponse;

pub(crate) fn Fn(
	RequestID:u64,

	Value:&impl serde::Serialize,
) -> Response<GenericResponse> {
	let Bytes = T!(serde_json::to_vec(Value) |> Default);

	Response::new(GenericResponse {
		request_identifier:RequestID,
		result:Bytes,
		error:None,
	})
}
