//! # LibraryMountain::Test::FeatureGates::Support::ROUTE_FEATURES: shared test helper

/// Route-branch features that must gate code and stay in `default`.
pub const Const: &[&str] =
	&["RouteCocoon", "RouteEmbedded", "RouteIPC", "RouteServer", "RouteWindow"];

use std::{
	fs,
	path::{Path, PathBuf},
};

use LibraryMountain::Generated_Transport;
use bbtree::unsync::{BBTreeMap, BBTreeSet};

use crate::Support::{
	Cfg_Features::Fn as Cfg_Features,
	Features::Fn as Features,
	Read_Tree::Fn as Read_Tree,
	Rust_Files::Fn as Rust_Files,
	UNWIRED_ALLOWLIST::Const as UNWIRED_ALLOWLIST,
};
