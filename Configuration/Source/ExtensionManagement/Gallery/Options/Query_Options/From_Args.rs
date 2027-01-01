//! # LibraryMountain::ExtensionManagement::Gallery::Options::Query_Options::From_Args: From_Args

impl OptionsQuery_Options {

	/// Reads the options from every object argument in order, later objects
	/// overriding earlier ones.
	pub fn From_Args(Arguments:&[Value]) -> Self {
		let mut Out = Self::default();

		for Each in Arguments {
			if let Value::Object(Object) = Each {
				Out = Self::From_Object(Object, &Out);
			}
		}

		Out
	}
}

use serde_json::{Map, Value};

use super::OptionsQuery_Options;
