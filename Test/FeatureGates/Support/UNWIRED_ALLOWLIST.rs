//! # LibraryMountain::Test::FeatureGates::Support::UNWIRED_ALLOWLIST: shared test helper

/// Declared features that do not yet gate any `cfg(feature = ...)` site.
///
/// Empty: every declared feature now gates code; the honesty gate fails a
/// new empty feature until it either gates code or is documented here.
pub const Const:&[&str] = &[];

use std::{
	collections::{BTreeMap, BTreeSet},
	fs,
	path::{Path, PathBuf},
};

use LibraryMountain::Generated_Transport;

use crate::Support::{
	Cfg_Features::Fn as Cfg_Features,
	Features::Fn as Features,
	ROUTE_FEATURES::Const as ROUTE_FEATURES,
	Read_Tree::Fn as Read_Tree,
	Rust_Files::Fn as Rust_Files,
};
