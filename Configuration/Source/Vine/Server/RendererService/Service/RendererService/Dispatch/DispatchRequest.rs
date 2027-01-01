//! # LibraryMountain::Vine::Server::RendererService::Service::RendererService::Dispatch::DispatchRequest: dispatch one request
//!
//! ## Contract
//!
//! - `Dispatch_Request(&self, Connection, RequestData) -> GenericResponse`:
//!   runs one validated request through the shared renderer dispatch seam and
//!   maps its outcome to a `GenericResponse`.
//! - `MUST` register the request in `ActiveOperations` and unregister it on
//!   completion, cancellation and error paths.
//! - Maps validation, parse, cancellation, dispatch and serialization failures
//!   to JSON-RPC error codes `-32602`, `-32700`, `-32800`, `-32000` and
//!   `-32603`.
//!
//! ## Limits
//!
//! - Cancellation races the dispatch future; cooperative cancel verbs are not
//!   invoked.

impl ServiceRendererService {

	/// Runs one validated request through the shared renderer dispatch seam
	/// and maps its outcome to a `GenericResponse`.
	pub(in super::super::super::super) async fn Dispatch_Request(
		&self,

		Connection:&Arc<RendererConnection::ContractRendererConnection>,

		RequestData:GenericRequest,
	) -> GenericResponse {
		let RequestIdentifier = RequestData.request_identifier;

		let MethodName = RequestData.method.clone();

		if let Err(Message) = ValidateMethod::Fn(&MethodName) {
			dev_log!(
				"grpc",

				"warn: [RendererService] Request [ID: {}] validation failed: {}",

				RequestIdentifier,

				Message
			);

			let ErrorData = serde_json::to_vec(
				&json!({ "detail": &Message, "method": &MethodName }),
			)
			.ok();

			return ErrorResponse::Fn(
				RequestIdentifier,

				-32602,

				Message,

				ErrorData,
			);
		}

		if let Err(Message) = ValidateParameter::Fn(&RequestData.parameter) {
			dev_log!(
				"grpc",

				"warn: [RendererService] Request [ID: {}] validation failed: {}",

				RequestIdentifier,

				Message
			);

			let ErrorData = serde_json::to_vec(
				&json!({ "detail": &Message, "method": &MethodName }),
			)
			.ok();

			return ErrorResponse::Fn(
				RequestIdentifier,

				-32602,

				Message,

				ErrorData,
			);
		}

		let ParametersValue = match ParseParameters::Fn(&RequestData.parameter)

		{
			Ok(Parsed) => Parsed,

			Err(Message) => {
				dev_log!(
					"grpc",

					"error: [RendererService] Failed to deserialize parameters \
					 for method '{}': {}",
					MethodName,

					Message
				);

				let ErrorData = serde_json::to_vec(
					&json!({ "detail": &Message, "method": &MethodName }),
				)
				.ok();

				return ErrorResponse::Fn(
					RequestIdentifier,

					-32700,

					format!(
						"Failed to deserialize parameters for method '{}': {}",

						MethodName, Message
					),

					ErrorData,
				);
			},
		};

		let Token = Self::Register_Operation(Connection, RequestIdentifier);

		let DispatchFuture = DispatchRendererMethod::Fn(
			{
				let Eliminated:&dyn RendererTransport = self.Transport.as_ref();

				Eliminated
			},

			MethodName.clone(),

			ParametersValue,

			None,
		);

		let DispatchResult = tokio::select! {
			_ = Token.cancelled() => {
				Self::Unregister_Operation(Connection, RequestIdentifier);

				dev_log!(
					"grpc",

					"[RendererService] Request [ID: {}] '{}' cancelled before \
					 completion",
					RequestIdentifier,

					MethodName
				);

				let ErrorData = serde_json::to_vec(
					&json!({ "detail": "cancelled via Cancel", "method": &MethodName }),
				)
				.ok();

				return ErrorResponse::Fn(
					RequestIdentifier,

					-32800,

					format!("Request '{}' cancelled", MethodName),

					ErrorData,
				);
			},

			Result_ = DispatchFuture => Result_,
		};

		Self::Unregister_Operation(Connection, RequestIdentifier);

		match DispatchResult {
			Ok(SuccessfulResult) => {
				SuccessResponse::Fn(RequestIdentifier, &SuccessfulResult)
			},

			Err(ErrorString) => {
				dev_log!(
					"grpc",

					"error: [RendererService] Request [ID: {}] failed: {}",

					RequestIdentifier,

					ErrorString
				);

				let ErrorData = serde_json::to_vec(
					&json!({ "detail": &ErrorString, "method": &MethodName }),
				)
				.ok();

				ErrorResponse::Fn(
					RequestIdentifier,

					-32000,

					ErrorString,

					ErrorData,
				)
			},
		}
	}
}

use std::sync::Arc;

use serde_json::json;

use Vine::Generated::{GenericRequest, GenericResponse};

use super::super::{
	super::super::{
		Contract::RendererConnection,
		Protocol::{
			ErrorResponse,
			ParseParameters,
			SuccessResponse,
			ValidateMethod,
			ValidateParameter,
		},
	},
	ServiceRendererService,
};

use crate::{
	Transport::RendererAdapter::{
		Contract::RendererTransport::ContractRendererTransport as RendererTransport,
		Operations::DispatchRendererMethod,
	},
	dev_log,
};
