//! # LibraryMountain::VSCode::base::common::uri::URI::file::Components: split a path into URI components
//!
//! ## Contract
//!
//! - `Fn(Text) -> (String, String)`: splits a filesystem path (or `file://`
//!   URL) into `(authority, path)` in decoded URI form; on Windows a drive path
//!   becomes `/C:/...` and a UNC path carries its host in `authority`.

/// Splits a filesystem path (or `file://` URL) into `(authority, path)` in
/// decoded URI form.
pub(super) fn Fn(Text:&str) -> (String, String) {

	if Text.starts_with("file://") {
		if let Ok(URL) = url::Url::parse(Text) {
			return (
				URL.host_str().unwrap_or("").to_string(),

				crate::VSCode::base::common::uri::URI::percentDecode::Fn(
					URL.path(),
				),
			);
		}
	}

	if let Ok(URL) = url::Url::from_file_path(std::path::Path::new(Text)) {
		return (
			URL.host_str().unwrap_or("").to_string(),

			crate::VSCode::base::common::uri::URI::percentDecode::Fn(
				URL.path(),
			),
		);
	}

	#[cfg(windows)]
	{
		let Raw = Text.replace('\\', "/");

		let Slashed = match Raw.strip_prefix("//?/") {
			Some(Rest) => {
				if let Some(Unc) = Rest
					.strip_prefix("UNC/")
					.or_else(|| Rest.strip_prefix("unc/"))

				{
					format!("//{Unc}")
				} else {
					Rest.to_string()
				}
			},

			None => Raw.clone(),
		};

		if let Some(Rest) = Slashed.strip_prefix("//") {
			return match Rest.split_once('/') {
				Some((Host, Tail)) => (Host.to_string(), format!("/{Tail}")),

				None => (Rest.to_string(), String::new()),
			};
		}

		let Bytes = Slashed.as_bytes();

		if Bytes.len() >= 2
			&& Bytes[0].is_ascii_alphabetic()

			&& Bytes[1] == b':'
		{
			return (String::new(), format!("/{Slashed}"));
		}

		return (String::new(), Slashed);
	}

	#[cfg(not(windows))]
	{
		(String::new(), Text.to_string())
	}
}
