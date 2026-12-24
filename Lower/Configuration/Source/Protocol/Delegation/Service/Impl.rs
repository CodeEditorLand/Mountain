//! # Protocol::Delegation::Service::Impl: the impl block of the service trait.

/// The impl block of the service trait.
pub(crate) fn Fn<'a>(Source:&'a syn::File) -> Result<&'a syn::ItemImpl, Vec<String>> {
	for Each in &Source.items {
		let syn::Item::Impl(Value) = Each else {
			continue;
		};

		let Trait = match &Value.trait_ {
			Some((Path, _)) => Path,

			None => continue,
		};

		match Trait.segments.last() {
			Some(Segment) => {
				match Segment.ident == TRAIT {
					true => return Ok(Value),

					false => {},
				}
			},

			None => {},
		}
	}

	Err(vec![format!("`{SOURCE}` has no `impl {TRAIT}`")])
}

use super::Source::Const as SOURCE;
use super::Trait::Const as TRAIT;
