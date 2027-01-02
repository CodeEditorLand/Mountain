//! # LibraryMountain::IPC::WindServiceHandlers::GitHub::Service::Request::RootSend: send one GitHub request and serialize status, body and metadata

/// Sends one GitHub request and serializes status, body and metadata.
pub(in crate::IPC::WindServiceHandlers::GitHub::Service) async fn Fn(Settings: Settings, Flag: &Arc<AtomicBool>) -> Value {
	let Response = match Ship::Fn(&Settings, Flag).await {
		Ok(Response) => Response,

		Err(Response) => return Response,
	};

	let Status = Response.status().as_u16();

	let RequestID = Response
		.headers()
		.get("x-github-request-id")
		.and_then(|Each| Each.to_str().ok())
		.and_then(ValidRequestID::Fn);

	let ServerDate = Response
		.headers()
		.get(reqwest::header::DATE)
		.and_then(|Each| Each.to_str().ok())
		.map(str::to_string);

	let RetryAfter = Response
		.headers()
		.get(reqwest::header::RETRY_AFTER)
		.and_then(|Each| Each.to_str().ok())
		.and_then(|Each| Each.trim().parse::<u64>().ok());

	let Remaining = Response
		.headers()
		.get("x-ratelimit-remaining")
		.and_then(|Each| Each.to_str().ok())
		.map(str::to_string);

	let Reset = Response
		.headers()
		.get("x-ratelimit-reset")
		.and_then(|Each| Each.to_str().ok())
		.map(str::to_string);

	let NextPath = Settings.ApiBase.as_deref().map(|Base| {
		NextPagePath::Fn(
			Base,
			&Settings.Url,
			Response
				.headers()
				.get(reqwest::header::LINK)
				.and_then(|Each| Each.to_str().ok()),
		)
	});

	let Now = NowMilliseconds::Fn();

	if !Settings.FollowRedirects && matches!(Status, 301 | 302 | 307 | 308) {
		let Location = Response
			.headers()
			.get(reqwest::header::LOCATION)
			.and_then(|Each| Each.to_str().ok())
			.map(str::to_string);

		return match ManualRedirectTarget::Fn(Location.as_deref(), &Settings.Url) {
			Ok(Target) => {
				if Flag.load(Ordering::Relaxed) {
					return CancelledResponse::Fn();
				}

				let mut Success = serde_json::Map::new();

				Success.insert(String::from("type"), json!("success"));

				Success.insert(String::from("status"), json!(Status));

				json!([Value::Object(Success), json!(Target)])
			},

			Err((Message, Kind)) => {
				RequestFailureResponse::Fn(
					&Message,
					Kind,
					Some(Status),
					None,
					None,
					None,
				)
			},
		};
	}

	let Body = match Settings.OmitBody {
		true => None,

		false => {
			match Settings.MaxBytes {
				Some(Maximum) => {
					match BoundedBody::Fn(Response, Maximum).await {
						Ok(Some(Text)) => Some(Text),

						Ok(None) => {
							return RequestFailureResponse::Fn(
								"GitHub repository file exceeded its byte limit.",
								"responseTooLarge",
								None,
								None,
								None,
								None,
							);
						},

						Err(Message) => {
							return RequestErrorResponse::Fn(&Message, "network");
						},
					}
				},

				None => {
					match Response.text().await {
						Ok(Text) => Some(Text),

						Err(Error) => {
							return RequestErrorResponse::Fn(
								&Error.to_string(),
								"network",
							);
						},
					}
				},
			}
		},
	};

	if Flag.load(Ordering::Relaxed) {
		return CancelledResponse::Fn();
	}

	let mut ResponseMetadata = serde_json::Map::new();

	if let Some(Each) = &RequestID {
		ResponseMetadata.insert(String::from("requestId"), json!(Each));
	}

	if let Some(Each) = &ServerDate {
		ResponseMetadata.insert(String::from("serverDate"), json!(Each));
	}

	if let Some(Each) = RetryAfter {
		ResponseMetadata.insert(String::from("retryAfterSeconds"), json!(Each));
	}

	if let Some(Body) = &Body {
		if Settings.GraphQL {
			if let Some((Message, Kind, Errors)) = GraphQLErrorsOf::Fn(Body) {
				let Metadata = match ResponseMetadata.is_empty() {
					true => None,

					false => Some(Value::Object(ResponseMetadata.clone())),
				};

				return RequestFailureResponse::Fn(
					&Message,
					Kind,
					Some(Status),
					None,
					Some(&Errors),
					Metadata.as_ref(),
				);
			}
		}
	}

	if let (Some(Deadline), Some(Cooldown)) = (
		Settings.Deadline,
		RateLimitCooldown::Fn(
			RetryAfter,
			Remaining.as_deref(),
			Reset.as_deref(),
			Now,
		),
	) {
		if Cooldown > 0.0 && Deadline - Now < Cooldown {
			return RateLimitResponse::Fn(Cooldown);
		}
	}

	let mut Metadata = serde_json::Map::new();

	if let Some(Each) = RequestID {
		Metadata.insert(String::from("requestId"), json!(Each));
	}

	if let Some(Each) = ServerDate {
		Metadata.insert(String::from("serverDate"), json!(Each));
	}

	if let Some(Each) = RetryAfter {
		Metadata.insert(String::from("retryAfterSeconds"), json!(Each));
	}

	if let Some(Each) = NextPath {
		match Each {
			Some(Path) => {
				Metadata.insert(String::from("nextPath"), json!(Path));
			},

			None => {
				Metadata.insert(String::from("nextPath"), Value::Null);
			},
		}
	}

	let mut Success = serde_json::Map::new();

	Success.insert(String::from("type"), json!("success"));

	Success.insert(String::from("status"), json!(Status));

	if !Metadata.is_empty() {
		Success.insert(String::from("metadata"), Value::Object(Metadata));
	}

	json!([Value::Object(Success), Body])
}

use std::sync::{
	Arc,
	atomic::{AtomicBool, Ordering},
};

use serde_json::{Value, json};

use super::{
	BoundedBody, NowMilliseconds, RateLimitCooldown, Settings::Struct as Settings,
	Ship,
};
use super::super::{
	Path::{ManualRedirectTarget, NextPagePath, ValidRequestID},
	Response::{
		CancelledResponse, GraphQLErrorsOf, RateLimitResponse,
		RequestErrorResponse, RequestFailureResponse,
	},
};
