//! # LibraryMountain::Test::FeatureGates::Support::ROUTE_FEATURES: shared test helper

use std::{
	collections::{BTreeMap, BTreeSet},
	fs,
	path::{Path, PathBuf},
};
use LibraryMountain::Generated_Transport;
use crate::Support::Read_Tree::Fn as Read_Tree;
use crate::Support::Cfg_Features::Fn as Cfg_Features;
use crate::Support::Features::Fn as Features;
use crate::Support::Rust_Files::Fn as Rust_Files;
use crate::Support::UNWIRED_ALLOWLIST::Const as UNWIRED_ALLOWLIST;

/// Route-branch features that must gate code and stay in `default`.
pub const Const:&[&str] =
	&["RouteCocoon", "RouteEmbedded", "RouteIPC", "RouteServer", "RouteWindow"];
