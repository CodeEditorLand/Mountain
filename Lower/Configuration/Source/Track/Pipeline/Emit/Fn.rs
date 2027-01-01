//! # Track::Pipeline::Emit::Fn: derive and lower one Mountain root.

/// Derive and lower one Mountain root.
pub fn Fn(Root: &Path) -> Result<PipelineEmit, String> {
	let Record = Derive(Root).map_err(|Each| Each.join("\n"))?;

	let Text = Generate(&Record)?;

	Ok(PipelineEmit { Input: Record.Input, Text })
}

use std::path::Path;

use super::Struct::PipelineEmit;
use crate::Track::Pipeline::{
	Derive::Fn as Derive,
	Generate::Fn::Fn as Generate,
};
