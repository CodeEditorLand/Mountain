//! # ReactorDescriptor::ResultKind: result encoding

/// The result encoding of a command descriptor.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReactorDescriptorResultKind {

	/// A JSON `serde_json::Value` reply.
	JSON,
}
