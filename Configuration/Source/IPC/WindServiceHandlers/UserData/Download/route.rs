//! # LibraryMountain::IPC::WindServiceHandlers::UserData::Download::route::Fn: handles `download:download`, returning `None` for any other command

/// Handles `download:download`, returning `None` for any other command.
///
/// # Errors
///
/// Returns an error string when the source or destination is missing or
/// invalid, the fetch fails or the file cannot be written.
pub(crate) async fn Fn(
	command: &str,

	Arguments: Vec<Value>,
) -> Option<Result<Value, String>> {
	if command != "download:download" {
		return None;
	}

	let From = Arguments
		.first()
		.and_then(|Each| {
			match Each {
				Value::String(Text) => Some(Text.clone()),

				Other => {
					Other
						.get("external")
						.and_then(Value::as_str)
						.map(str::to_string)
				},
			}
		})
		.unwrap_or_default();

	let (From, Target) = match (
		From.is_empty(),
		Arguments.get(1).and_then(super::Target_Path::Fn),
	) {
		(true, _) => {
			return Some(Err(String::from(
				"download:download requires a source URI",
			)));
		},

		(false, None) => {
			return Some(Err(String::from(
				"download:download requires a destination path",
			)));
		},

		(false, Some(Target)) => (From, Target),
	};

	if !(From.starts_with("http://") || From.starts_with("https://")) {
		return Some(Err(format!(
			"download:download: unsupported source `{From}`"
		)));
	}

	if let Some(Parent) = Target.parent() {
		if let Err(Error) = tokio::fs::create_dir_all(Parent).await {
			return Some(Err(format!(
				"download:download: directory {} unavailable: {Error}",
				Parent.display()
			)));
		}
	}

	let Bytes = match reqwest::Client::builder()
		.user_agent(format!("Land/{}", env!("CARGO_PKG_VERSION")))
		.connect_timeout(Duration::from_secs(10))
		.timeout(Duration::from_secs(120))
		.build()
	{
		Ok(Client) => {
			match Client.get(&From).send().await {
				Ok(Response) => {
					match Response.status().is_success() {
						true => {
							match Response.bytes().await {
								Ok(Bytes) => Bytes,

								Err(Error) => {
									return Some(Err(format!(
										"download:download: body unreadable: \
										 {Error}"
									)));
								},
							}
						},

						false => {
							return Some(Err(format!(
								"download:download: source answered {}",
								Response.status()
							)));
						},
					}
				},

				Err(Error) => {
					return Some(Err(format!(
						"download:download: request failed: {Error}"
					)));
				},
			}
		},

		Err(Error) => {
			return Some(Err(format!(
				"download:download: client build failed: {Error}"
			)));
		},
	};

	match tokio::fs::write(&Target, &Bytes).await {
		Ok(_) => {
			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"WindServiceHandlers:Download",
				),
			))
		},

		Err(Error) => {
			Some(Err(format!(
				"download:download: writing {} failed: {Error}",
				Target.display()
			)))
		},
	}
}

use std::time::Duration;

use serde_json::Value;
