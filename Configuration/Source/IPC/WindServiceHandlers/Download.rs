//! # Mountain::IPC::WindServiceHandlers::Download
//!
//! ## What this is
//!
//! Wire method `download:download(from, to)`: fetches `from` (an http/https
//! URL) and writes the bytes to the filesystem path `to` names (a `file://`
//! string, an absolute path, or a URI component object), creating parent
//! directories as needed.
//!
//! ## Why it exists
//!
//! The workbench's `IDownloadService` channel was a stub (`{"download":
//! undefined}`), so any download through it did nothing; Mountain already
//! fetches and writes bytes for the gallery and update flows.
//!
//! ## What it refuses
//!
//! - A missing source or destination, a non-http(s) source, a failed fetch or a
//!   failed write: an error string naming the step, never a claimed download.

use serde_json::Value;

/// The destination path named by the second argument.
fn Target_Path(Value:&Value) -> Option<std::path::PathBuf> {
	let Raw = match Value {
		Value::String(Text) => Text.clone(),

		Other => Other.get("path")?.as_str()?.to_string(),
	};

	match url::Url::parse(&Raw) {
		Ok(Parsed) if Parsed.scheme() == "file" => {
			Parsed
				.to_file_path()
				.ok()
				.or_else(|| Some(std::path::PathBuf::from(Parsed.path())))
		},

		_ => Some(std::path::PathBuf::from(Raw)),
	}
}

pub(crate) async fn route(
	command:&str,

	Arguments:Vec<Value>,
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

	let Target = Arguments.get(1).and_then(Target_Path);

	let (From, Target) = match (From.is_empty(), Target) {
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
		Ok(_) => Some(Ok(Value::Null)),

		Err(Error) => {
			Some(Err(format!(
				"download:download: writing {} failed: {Error}",
				Target.display()
			)))
		},
	}
}
