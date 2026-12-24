//! # Track::Pipeline::Emit::Fn: derive and lower one Mountain root.

/// Derive and lower one Mountain root.
pub fn Fn(Root:&Path) -> Result<Struct, String> {
	let Record = Derive(Root).map_err(|Each| Each.join("\n"))?;

	let Text = Generate(&Record)?;

	Ok(Struct { Input:Record.Input, Text })
}

use std::path::Path;
use super::Struct::Struct;
use crate::Track::Pipeline::Derive::Fn as Derive;
use crate::Track::Pipeline::Generate::Fn::Fn as Generate;
