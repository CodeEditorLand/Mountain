//! # Protocol::Delegation::Stat::Read::Method: every path segment named in one function or method body.

/// Every path segment named in one function or method body.
///
/// The subject may be a free function or an impl method, so both are searched;
/// a reader that only looked at items would report the file as having no
/// subject.
pub(crate) fn Fn(
	Source: &syn::File,

	Name: &str,
) -> Result<BBTreeSet<String>, Vec<String>> {
	// The subject may be a free function (`StatFileImpl` in the Common
	// reader) or an impl method.
	for Each in &Source.items {
		let syn::Item::Fn(Function) = Each else {
			continue;
		};

		match Function.sig.ident == Name {
			true => return Ok(Names(&Function.block)),

			false => {},
		}
	}

	for Each in &Source.items {
		let syn::Item::Impl(Value) = Each else {
			continue;
		};

		for One in &Value.items {
			let syn::ImplItem::Fn(Function) = One else {
				continue;
			};

			match Function.sig.ident == Name {
				true => return Ok(Names(&Function.block)),

				false => {},
			}
		}
	}

	Err(vec![format!("no `{Name}` function or method")])
}

use bbtree::unsync::BBTreeSet;

use super::Names::Fn as Names;
