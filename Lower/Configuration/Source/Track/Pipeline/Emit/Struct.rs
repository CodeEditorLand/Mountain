//! # Track::Pipeline::Emit::Struct: one emission.

/// One emission: the generated source and the files it was derived from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PipelineEmit {
	/// The generated Rust.
	pub Text: String,

	/// Every file the derivation read, relative to Mountain's root.
	pub Input: Vec<String>,
}
