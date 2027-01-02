//! # LibraryMountain::IPC::WindServiceHandlers::GitHub::Service::Request::Ship: send one HTTP request with the shared outbound client and serialized failures

/// Sends one HTTP request with the shared outbound client and serialized
/// failures.
pub(in crate::IPC::WindServiceHandlers::GitHub::Service) async fn Fn(
	Settings: &Settings,

	Flag: &Arc<AtomicBool>,
) -> Result<reqwest::Response, Value> {
	if Flag.load(Ordering::Relaxed) {
		return Err(CancelledResponse::Fn());
	}

	let Client = match Settings.FollowRedirects {
		true => crate::ExtensionManagement::Gallery::Transport::Client::Fn(),

		false => {
			crate::ExtensionManagement::Gallery::Transport::Client::NoRedirect()
		},
	}
	.map_err(|Error| RequestErrorResponse::Fn(&Error, "network"))?;

	let Method = match Settings.Method.as_str() {
		"HEAD" => reqwest::Method::HEAD,

		"POST" => reqwest::Method::POST,

		"PUT" => reqwest::Method::PUT,

		"PATCH" => reqwest::Method::PATCH,

		"DELETE" => reqwest::Method::DELETE,

		_ => reqwest::Method::GET,
	};

	let mut Builder = Client.request(Method, &Settings.Url);

	if let Some(Accept) = &Settings.Accept {
		Builder = Builder.header(reqwest::header::ACCEPT, Accept);
	}

	if let Some(Token) = &Settings.Token {
		Builder = Builder
			.header(reqwest::header::AUTHORIZATION, format!("Bearer {Token}"));
	}

	if let Some(Body) = &Settings.Body {
		Builder = Builder
			.header(reqwest::header::CONTENT_TYPE, "application/json")
			.body(Body.clone());
	}

	if let Some(Deadline) = Settings.Deadline {
		let Now = std::time::SystemTime::now()
			.duration_since(std::time::UNIX_EPOCH)
			.map(|Each| Each.as_millis() as f64)
			.unwrap_or(0.0);

		let Remaining = Deadline - Now;

		if Remaining <= 0.0 {
			return Err(TimeoutResponse::Fn(false));
		}

		Builder = Builder
			.timeout(std::time::Duration::from_millis(Remaining as u64 + 1));
	}

	match Builder.send().await {
		Ok(Response) => Ok(Response),

		Err(Error) => {
			match Error.is_timeout() {
				true => Err(TimeoutResponse::Fn(true)),

				false => {
					Err(RequestErrorResponse::Fn(&Error.to_string(), "network"))
				},
			}
		},
	}
}

use std::sync::{
	Arc,
	atomic::{AtomicBool, Ordering},
};

use serde_json::Value;

use super::Settings::Struct as Settings;
use super::super::Response::{
	CancelledResponse, RequestErrorResponse, TimeoutResponse,
};
