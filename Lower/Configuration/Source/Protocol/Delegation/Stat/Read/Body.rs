//! # Protocol::Delegation::Stat::Read::Body: every path segment named in one function body.

use bbtree::unsync::BBTreeSet;
use super::Method::Fn as Method;
use super::Names::Fn as Names;

/// Every path segment named in one function body.
pub(crate) fn Fn(
	Source:&syn::File,

	Name:&str,
) -> Result<BBTreeSet<String>, Vec<String>> {
	match crate::Track::Syntax::Function::Fn(Source, Name) {
		Some(Each) => Ok(Names(&Each.block)),

		None => Method(Source, Name),
	}
}
