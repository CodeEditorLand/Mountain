//! # Protocol::Delegation::Service::Fn: derive the delegation surface from one Mountain root.

/// Derive the delegation surface from one Mountain root.
pub fn Fn(
	Root: &Path,
) -> Result<Vec<Delegate::DelegationDelegate>, Vec<String>> {
	let Parsed = crate::Track::Syntax::Read::Fn(&Root.join(SOURCE))?;

	let Impl = Impl(&Parsed)?;

	let mut Out: Vec<Delegate::DelegationDelegate> = Vec::new();

	for Each in &Impl.items {
		let syn::ImplItem::Fn(Value) = Each else {
			continue;
		};

		let Name = Value.sig.ident.to_string();

		let Request = Request(&Value.sig).ok_or_else(|| {
			vec![format!("`{Name}` has no readable request type")]
		})?;

		let Response = Response(&Value.sig).ok_or_else(|| {
			vec![format!("`{Name}` has no readable response type")]
		})?;

		let (Kind, Call) = Shape(&Value.block);

		Out.push(Delegate::DelegationDelegate {
			Call,
			Kind,
			Name,
			Request,
			Response,
		});
	}

	match Out.is_empty() {
		true => Err(vec![format!("`{SOURCE}` declares no `{TRAIT}` method")]),

		false => Ok(Out),
	}
}

use std::path::Path;

use super::{
	Body::Shape::Fn as Shape,
	Impl::Fn as Impl,
	Signature::{Request::Fn as Request, Response::Fn as Response},
	Source::Const as SOURCE,
	Trait::Const as TRAIT,
};
use crate::Protocol::Delegation::Delegate;
