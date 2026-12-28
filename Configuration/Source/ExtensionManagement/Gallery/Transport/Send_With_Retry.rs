//! # LibraryMountain::ExtensionManagement::Gallery::Transport::Send_With_Retry: Send_With_Retry

/// Sends one gallery GET request with a bounded retry for transport failures
/// and transient HTTP statuses (408, 425, 429 and 5xx). Returns the final
/// response even when its status is an error so the caller can report the
/// status and body; returns `Err` only when every attempt failed at the
/// transport level or the client could not be built.
pub(in crate::ExtensionManagement::Gallery) async fn Fn(
	Url:&str,
) -> Result<reqwest::Response, String> {

	const Attempts:usize = 3;

	let Client = Client::Fn()?;

	let mut Last_Error = String::new();

	for Attempt in 0..Attempts {
		match Client.get(Url).send().await {
			Ok(Response) => {
				let Status = Response.status();

				let Retryable = matches!(Status.as_u16(), 408 | 425 | 429)

					|| Status.is_server_error();

				if !Retryable || Attempt + 1 >= Attempts {
					return Ok(Response);
				}

				Last_Error = format!("HTTP {Status}");
			},

			Err(Error) => {
				if Attempt + 1 >= Attempts {
					return Err(format!(
						"gallery: request to {Url} failed after {Attempts} \
						 attempts: {Error:#}"
					));
				}

				Last_Error = format!("{Error:#}");
			},
		}

		tokio::time::sleep(std::time::Duration::from_millis(250u64 << Attempt))
			.await;
	}

	Err(format!(
		"gallery: request to {Url} failed after {Attempts} attempts: \
		 {Last_Error}"
	))
}

use crate::ExtensionManagement::Gallery::Transport::Client;
