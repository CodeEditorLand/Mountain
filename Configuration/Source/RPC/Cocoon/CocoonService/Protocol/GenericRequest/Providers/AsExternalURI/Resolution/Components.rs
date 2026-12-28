//! # Providers::AsExternalURI::Resolution::Components: shared reply shape

/// Renders a resolved URI as the shared `URIComponents`-shaped reply: the
/// five `URI.revive()` fields plus the resolved `uri` string.
pub fn Fn(Resolved:&Url) -> Value {

	json!({
		"authority": Resolved.authority(),
		"fragment": Resolved.fragment().unwrap_or(""),
		"path": Resolved.path(),
		"query": Resolved.query().unwrap_or(""),
		"scheme": Resolved.scheme(),
		"uri": Resolved.as_str(),
	})
}

use serde_json::{Value, json};

use url::Url;
