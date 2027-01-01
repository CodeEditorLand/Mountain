//! # LibraryMountain::RPC::Cocoon::CocoonService::URIToPath: URI to filesystem path

impl CocoonCocoonService {

	/// Converts a `file://` URI or bare absolute path to a filesystem path.
	///
	/// Virtual schemes (`untitled:`, `output:`, `vscode-*:`, `extension*:`) and
	/// unknown schemes return `None`, as do an absent URI and an empty value.
	pub(in super::super) fn URIToPath(
		uri_opt:Option<&URI>,
	) -> Option<std::path::PathBuf> {
		let value = uri_opt?.value.as_str();

		if value.is_empty() {
			return None;
		}

		// A `file://` URI is URI syntax, not a filesystem path: percent
		// escapes and the Windows `/C:/...` drive form must be decoded with
		// `URL::to_file_path`. Stripping the literal prefix left
		// `/C:/...`, which no Windows file API accepts.
		if value.starts_with("file://") {
			return Some(
				crate::VSCode::base::common::uri::URI::file::ToPath::Fn(value),
			);
		}

		// Bare absolute path (Unix or Windows drive).
		if value.starts_with('/')

			|| (value.len() > 2
				&& value.as_bytes()[1] == b':'
				&& value.as_bytes()[0].is_ascii_alphabetic()
				&& (value.as_bytes()[2] == b'\\'
					|| value.as_bytes()[2] == b'/'))

		{
			return Some(std::path::PathBuf::from(value));
		}

		match value.split_once(':') {
			Some((scheme, _)) => {
				// RFC 3986 scheme = ALPHA *( ALPHA / DIGIT / "+" / "-" / "." )
				if !(scheme
					.as_bytes()
					.first()
					.is_some_and(|B| B.is_ascii_alphabetic())
					&& scheme.bytes().all(|B| {
						B.is_ascii_alphanumeric()

							|| B == b'+'
							|| B == b'-'
							|| B == b'.'
					})) {
					// Colon inside a bare relative path - treat as a path.
					return Some(std::path::PathBuf::from(value));
				}

				if matches!(scheme, "untitled" | "output")

					|| scheme.starts_with("vscode-")

					|| scheme.starts_with("extension")

				{
					dev_log!(
						"cocoon",

						"[CocoonService] URIToPath: virtual scheme '{}' has \
						 no filesystem path: {}",
						scheme,

						value
					);

					return None;
				}

				dev_log!(
					"cocoon",

					"warn: [CocoonService] URIToPath: unknown scheme '{}' - \
					 refusing to treat as disk path: {}",
					scheme,

					value
				);

				None
			},

			// Bare relative path.
			None => Some(std::path::PathBuf::from(value)),
		}
	}
}

use Vine::Generated::URI;

use crate::dev_log;

use super::super::CocoonCocoonService;
