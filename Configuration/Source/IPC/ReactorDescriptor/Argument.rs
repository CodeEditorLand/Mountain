//! # ReactorDescriptor::Argument: read one declared argument
//!
//! ## Contract
//!
//! - `Fn(spec, arguments) -> Option<&Value>`: `Positional(index)` reads
//!   `arguments.get(index)`; `Named(key)` reads `arguments.first()?.get(key)`;
//!   `Field { index, key }` reads `arguments.get(index)?.get(key)`.
//!
//! ## Limits
//!
//! - Named arguments are read from the first argument object only.

/// Reads the raw value for one declared argument, if present.
pub fn Fn<'a>(
	Spec: &ArgSpec::ArgumentSpec,

	Arguments: &'a [Value],
) -> Option<&'a Value> {
	match Spec.source {
		ArgSource::ArgumentSource::Positional(Index) => Arguments.get(Index),

		ArgSource::ArgumentSource::Named(Key) => {
			Arguments.first().and_then(|Argument| Argument.get(Key))
		},

		ArgSource::ArgumentSource::Field { index, key } => {
			Arguments.get(index).and_then(|Argument| Argument.get(key))
		},
	}
}

use serde_json::Value;

use super::{ArgSource, ArgSpec};
