//! # Protocol::Source::Feature::Report::Undeclared: the features tested but not declared.

use std::path::Path;
use bbtree::unsync::BBTreeSet;
use super::super::Read::Declared::Fn as Declared;
use super::super::Read::Referenced::Fn as Referenced;

/// The features the source tests but the manifest does not declare.
pub fn Fn(Root:&Path) -> Result<Vec<String>, Vec<String>> {
	let Declared = Declared(Root)?;

	let Referenced = Referenced(Root)?;

	Ok(Referenced.difference(&Declared).cloned().collect())
}
