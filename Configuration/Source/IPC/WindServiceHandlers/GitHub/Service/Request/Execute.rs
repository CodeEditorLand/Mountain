//! # LibraryMountain::IPC::WindServiceHandlers::GitHub::Service::Request::Execute: dispatch one GitHub API request for the lease named by `ClientID`

/// Dispatches one GitHub API request for the lease named by `ClientID`.
pub(in crate::IPC::WindServiceHandlers::GitHub) async fn Fn(
	ClientID: &str,

	Target: &str,

	Request: &Value,

	BodyText: Option<&str>,

	Flag: &Arc<AtomicBool>,
) -> Value {
	if Flag.load(Ordering::Relaxed) {
		return CancelledResponse::Fn();
	}

	let Lease = { Locked::Fn().Leases.get(ClientID).cloned() };

	let Some(Lease) = Lease else {
		return RequestErrorResponse::Fn(
			"GitHub client lease is not available for this connection",
			"authorization",
		);
	};

	let Method =
		FieldText::Fn(Request, "method").unwrap_or("GET").to_ascii_uppercase();

	if !matches!(
		Method.as_str(),
		"HEAD" | "GET" | "POST" | "PUT" | "PATCH" | "DELETE"
	) {
		return RequestErrorResponse::Fn(
			"Unsupported GitHub request method",
			"validation",
		);
	}

	let Read = Method == "GET" || Method == "HEAD";

	if BodyText.is_some() && Read {
		return RequestErrorResponse::Fn(
			"GitHub request body must be serialized JSON on a non-read operation",
			"validation",
		);
	}

	let Path = FieldText::Fn(Request, "path").unwrap_or_default();

	let Authentication = FieldText::Fn(Request, "authentication");

	let ResponseBody = FieldText::Fn(Request, "responseBody");

	let Manual = FieldText::Fn(Request, "redirect") == Some("manual");

	if let Err(Error) = PolicyValidate::Fn(Request) {
		return ErrorResponse::Fn(&Error);
	}

	let Deadline = Request
		.get("options")
		.and_then(|Each| Each.get("deadline"))
		.and_then(Value::as_f64);

	match Target {
		"rawContent" => {
			if Method != "GET" || ResponseBody != Some("text") || Manual {
				return RequestErrorResponse::Fn(
					"GitHub raw content only supports text downloads",
					"validation",
				);
			}

			if Authentication == Some("required") {
				return RequestErrorResponse::Fn(
					"GitHub raw content downloads must be anonymous",
					"authentication",
				);
			}

			let Some(RawBase) = &Lease.RawBaseUri else {
				return RequestErrorResponse::Fn(
					"The requested API endpoint is not configured for this client",
					"validation",
				);
			};

			let Some(Url) = RawContentUrl::Fn(RawBase, Path) else {
				return RequestErrorResponse::Fn(
					"GitHub raw content requires an immutable commit path",
					"validation",
				);
			};

			RootSend::Fn(
				Settings {
					Url,

					Method,

					Token: None,

					Accept: None,

					Body: None,

					Deadline,

					OmitBody: false,

					ApiBase: None,

					FollowRedirects: true,

					MaxBytes: Some(RawContentByteLimit::Const),

					GraphQL: false,
				},
				Flag,
			)
			.await
		},

		"graphql" => {
			let AcceptInvalid = FieldText::Fn(Request, "accept")
				.is_some_and(|Each| Each != "application/json");

			if Method != "POST"
				|| Path != "/"
				|| Manual
				|| AcceptInvalid
				|| (ResponseBody.is_some() && ResponseBody != Some("json"))
				|| BodyText.map(str::is_empty).unwrap_or(true)
			{
				return RequestErrorResponse::Fn(
					"GitHub GraphQL requires a JSON POST to its fixed endpoint",
					"validation",
				);
			}

			if Lease.Authorization.is_none() {
				return RequestErrorResponse::Fn(
					"GitHub GraphQL requests require an authenticated client",
					"authentication",
				);
			}

			RootSend::Fn(
				Settings {
					Url: Lease.GraphQlUri.clone(),

					Method,

					Token: Some(Lease.Token.clone()),

					Accept: Some(String::from("application/json")),

					Body: BodyText.map(str::to_string),

					Deadline,

					OmitBody: false,

					ApiBase: None,

					FollowRedirects: true,

					MaxBytes: None,

					GraphQL: true,
				},
				Flag,
			)
			.await
		},

		"rest" => {
			let Token = match &Lease.Authorization {
				Some(_) => Some(Lease.Token.clone()),

				None => {
					if !Read || Authentication == Some("required") {
						return RequestErrorResponse::Fn(
							"GitHub authentication is required",
							"authentication",
						);
					}

					None
				},
			};

			let Url = match ReadUrl::Fn(&Lease.ApiBaseUri, Path) {
				Ok(Url) => Url,

				Err(Message) => {
					return RequestErrorResponse::Fn(Message, "validation");
				},
			};

			let Accept = FieldText::Fn(Request, "accept")
				.unwrap_or("application/vnd.github+json")
				.to_string();

			RootSend::Fn(
				Settings {
					Url,

					Method,

					Token,

					Accept: Some(Accept),

					Body: BodyText.map(str::to_string),

					Deadline,

					OmitBody: ResponseBody == Some("none") || Manual,

					ApiBase: Some(Lease.ApiBaseUri.clone()),

					FollowRedirects: !Manual,

					MaxBytes: None,

					GraphQL: false,
				},
				Flag,
			)
			.await
		},

		_ => {
			RequestErrorResponse::Fn(
				"The requested API endpoint is not configured for this client",
				"validation",
			)
		},
	}
}

use std::sync::{
	Arc,
	atomic::{AtomicBool, Ordering},
};

use serde_json::Value;

use super::{
	PolicyValidate, RawContentByteLimit, RootSend, Settings::Struct as Settings,
};
use super::super::{
	Argument::FieldText,
	Path::{RawContentUrl, ReadUrl},
	Response::{CancelledResponse, ErrorResponse, RequestErrorResponse},
	Table::Locked,
};
