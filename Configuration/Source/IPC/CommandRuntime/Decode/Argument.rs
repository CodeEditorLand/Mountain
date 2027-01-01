//! # LibraryMountain::IPC::CommandRuntime::Decode::Argument: read one declared argument
//!
//! Delegates to `ReactorDescriptor::Argument`, the shared argument reader.

/// Reads the raw value for one declared argument, if present.
pub fn Fn<'a>(
	Spec: &ArgSpec::ArgumentSpec,

	Arguments: &'a [Value],
) -> Option<&'a Value> {
	crate::IPC::ReactorDescriptor::Argument::Fn(Spec, Arguments)
}

use serde_json::Value;

use crate::IPC::CommandDescriptor::ArgSpec;
