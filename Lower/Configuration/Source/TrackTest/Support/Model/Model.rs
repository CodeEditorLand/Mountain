//! # TrackTest::Support::Model::Model: the derived model for this tree.

/// The derived model for this tree.
pub(crate) fn Fn() -> Record::Struct {
	M!(Take_Ok(Derive::Fn(&Root()), Each, Each, {
		panic!("the derivation must read this tree:\n{}", Each.join("\n"))
	}))
}

use crate::Track::Model::Record;
use crate::Track::Pipeline::Derive;
use super::Root::Fn as Root;
