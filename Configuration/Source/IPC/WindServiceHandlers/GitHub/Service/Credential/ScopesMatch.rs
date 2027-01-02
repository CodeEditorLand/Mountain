//! # LibraryMountain::IPC::WindServiceHandlers::GitHub::Service::Credential::ScopesMatch: whether every requested scope is granted

/// Whether every requested scope is granted by the session (case-insensitive).
pub(in crate::IPC::WindServiceHandlers::GitHub::Service) fn Fn(Granted: &[String], Requested: &[String]) -> bool {
	Requested.iter().all(|Wanted| {
		Granted.iter().any(|Each| Each.eq_ignore_ascii_case(Wanted))
	})
}
