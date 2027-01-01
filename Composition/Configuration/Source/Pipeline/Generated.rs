//! # MountainComposition::Pipeline::Generated: The Rest-derived directory the generated tables are written to.

/// The Rest-derived directory the generated tables are written to.
pub(crate) fn Fn() -> PathBuf { PathBuf::from(SourceGeneratedRoot) }

use std::path::PathBuf;

use crate::Pipeline::SourceGeneratedRoot::Const as SourceGeneratedRoot;
