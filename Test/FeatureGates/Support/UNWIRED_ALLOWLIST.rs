//! # LibraryMountain::Test::FeatureGates::Support::UNWIRED_ALLOWLIST: shared test helper

use std::{
	collections::{BTreeMap, BTreeSet},
	fs,
	path::{Path, PathBuf},
};
use LibraryMountain::Generated_Transport;
use crate::Support::Read_Tree::Fn as Read_Tree;
use crate::Support::Cfg_Features::Fn as Cfg_Features;
use crate::Support::Features::Fn as Features;
use crate::Support::ROUTE_FEATURES::Const as ROUTE_FEATURES;
use crate::Support::Rust_Files::Fn as Rust_Files;

/// Declared features that do not yet gate any `cfg(feature = ...)` site.
///
/// Empty: every declared feature now gates code; the honesty gate fails a
/// new empty feature until it either gates code or is documented here.
pub const Const:&[&str] = &[];
