//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::LoggerMessage: join logger message arguments
//!

/// Joins `logger:*` message arguments into one string: the first argument is
/// the logger id, the rest are the message parts; a single string argument is
/// the message itself.
pub(super) fn Fn(Arguments:&[Value]) -> String {
	if Arguments.len() >= 2 {
		{
			let Eliminated:Vec<String> = Arguments
				.iter()
				.skip(1)
				.filter_map(|Each| {
					Each.as_str()
						.map(str::to_owned)
						.or_else(|| serde_json::to_string(Each).ok())
				})
				.collect();

			Eliminated
		}
		.join(" ")
	} else {
		Arguments
			.first()
			.and_then(|Each| Each.as_str().map(str::to_owned))
			.unwrap_or_default()
	}
}

use serde_json::Value;
