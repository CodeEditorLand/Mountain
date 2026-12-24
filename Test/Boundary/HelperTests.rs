//! # LibraryMountain::Test::Boundary::HelperTests: shared boundary helper tests

use bbtree::unsync::BBTreeSet;
use serde_json::Value;
use LibraryMountain::{
	Boundary::{self},
	Generated::Index::Surfaces::SURFACES,
};
use LibraryMountain as Mountain;

Common::Boundary_Helper_Tests!(Mountain);
