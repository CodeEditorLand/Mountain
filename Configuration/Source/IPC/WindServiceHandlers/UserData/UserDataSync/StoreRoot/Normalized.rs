//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::StoreRoot::Normalized: URL spelling normalisation for store URL comparisons

/// URL spelling normalisation for store URL comparisons.
pub fn Fn(Url: &str) -> String {
	let Trimmed = Url.trim().trim_end_matches('/');

	match Trimmed.split_once("://") {
		Some((Scheme, Rest)) => {
			format!("{}://{}", Scheme.to_ascii_lowercase(), Rest)
		},

		None => format!("fiddee://{}", Trimmed.trim_start_matches('/')),
	}
}
