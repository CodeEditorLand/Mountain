//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericRequest::Passthrough::Track_Method: `$scm:` method normaliser

/// Maps a bare SCM method name to its `$scm:` wire name.
pub(super) fn Fn(Method:&str) -> String {

	match super::SCM_METHODS::Const.contains(&Method) {
		true => format!("$scm:{}", Method),

		false => Method.to_string(),
	}
}
