//! # LibraryMountain::IPC::ReactorCodecs::Summary: deterministic codec counts
//!
//! ## Contract
//!
//! - `codecs` is the number of method codecs, `params` the total number of
//!   declared parameters, and `returns` the number of return shapes (one per
//!   method).
//! - `unknown_shapes` is the total number of `Shape::Unknown` nodes across
//!   every parameter and return shape; `named_refs` is the total number of
//!   `Shape::UnknownNamed` nodes.
//! - `descriptor_codecs` is `DescriptorCodec::All().len()`: the twelve
//!   `ReactorCommands` file wires when that feature is enabled plus the 161
//!   `ReactorDomainCommands` wires when that feature is enabled (zero without
//!   both).
//! - `lines()` renders sorted `key=value` lines for reports and tests.
//!
//! ## Limits
//!
//! - Counts describe parsed metadata only; they do not measure runtime
//!   validation coverage or behavioural parity.

/// Deterministic counts over one codec collection.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Summary {
	/// Number of method codecs.
	pub codecs: usize,

	/// Total number of declared parameters.
	pub params: usize,

	/// Number of return shapes (one per method codec).
	pub returns: usize,

	/// Total `Shape::Unknown` nodes across parameters and returns.
	pub unknown_shapes: usize,

	/// Total `Shape::UnknownNamed` nodes across parameters and returns.
	pub named_refs: usize,

	/// Number of descriptor codecs derived from command descriptors.
	pub descriptor_codecs: usize,
}

impl Summary {
	/// Count a codec collection.
	pub fn Build(Codecs: &Codecs) -> Self {
		let mut Params = 0usize;

		let mut Returns = 0usize;

		let mut Unknown = 0usize;

		let mut Named = 0usize;

		for Method in Codecs.iter() {
			Returns += 1;

			Unknown += Method.returns.Unknown_Count();

			Named += Method.returns.Named_Ref_Count();

			for Param in &Method.params {
				Params += 1;

				Unknown += Param.shape.Unknown_Count();

				Named += Param.shape.Named_Ref_Count();
			}
		}

		Self {
			codecs: Codecs.len(),

			params: Params,

			returns: Returns,

			unknown_shapes: Unknown,

			named_refs: Named,

			descriptor_codecs: super::DescriptorCodec::All().len(),
		}
	}

	/// Sorted `key=value` lines for reports.
	pub fn lines(&self) -> Vec<String> {
		vec![
			format!("codecs={}", self.codecs),
			format!("descriptor_codecs={}", self.descriptor_codecs),
			format!("named_refs={}", self.named_refs),
			format!("params={}", self.params),
			format!("returns={}", self.returns),
			format!("unknown_shapes={}", self.unknown_shapes),
		]
	}
}

use super::Codecs;
