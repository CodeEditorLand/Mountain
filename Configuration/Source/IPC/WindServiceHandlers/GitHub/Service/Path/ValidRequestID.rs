//! # LibraryMountain::IPC::WindServiceHandlers::GitHub::Service::Path::ValidRequestID: accept one GitHub request identifier in the upstream header format

/// Accepts one GitHub request identifier in the upstream header format.
pub(in crate::IPC::WindServiceHandlers::GitHub::Service) fn Fn(Value: &str) -> Option<String> {
	if Value.len() > 128 {
		return None;
	}

	let Parts: Vec<&str> = Value.split(':').collect();

	if Parts.len() != 5 {
		return None;
	}

	for Part in &Parts {
		if Part.is_empty()
			|| Part.len() > 16
			|| !Part.chars().all(|Each| Each.is_ascii_hexdigit())
		{
			return None;
		}
	}

	Some(Value.to_string())
}
