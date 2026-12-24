//! # LibraryMountain::Test::RouteGenerated::Derived::Four_Way_Validation_Parity_On_Generated_Combinations: Four_Way_Validation_Parity_On_Generated_Combinations

use LibraryMountain::{
	Generated::Index::Route::{COUNT, INVARIANTS, ROUTES, Row},
	Route::{
		self,
		Dimension::{ExtensionHost, Shell, Transport, Workbench},
		Lookup::{self, Overlay_Route, Preset, Profile_Route},
		Record::{self, Struct},
		Resolution::{self, Validate},
	},
};
use crate::Support::Compile_For::Fn as Compile_For;
use crate::Support::Derived_Overlays::Fn as Derived_Overlays;
use crate::Support::Derived_Profiles::Fn as Derived_Profiles;
use crate::Support::Same_Dims::Fn as Same_Dims;
use crate::Support::Struct_Of::Fn as Struct_Of;

#[test]
fn Fn() {
	let mut Combinations = 0usize;

	for Row in ROUTES.iter().filter(|Row| Row.Kind == "Combination") {
		Combinations += 1;

		let Generated = Struct_Of(Row, "Combination")
			.unwrap_or_else(|Error| panic!("{Error}"));

		assert_eq!(
			Resolution::Validate::Fn(&Generated),
			Ok(()),
			"Mountain must accept generated combination {}",
			Row.ID
		);
	}

	assert_eq!(Combinations, 120, "120 generated valid combinations");

	let Root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));

	let Vine = std::fs::read_to_string(
		Root.join("../Vine/Configuration/Source/Route/PolicyResolve/Policy_Of.rs"),
	)
	.expect("read Vine Policy_Of.rs");

	// Vine has no transport allow-list: `Policy_Of` maps the generated
	// dimensions and only special-cases the `Bridge` transport, and the Vine
	// policy enum keeps its four variants.
	assert!(
		Vine.contains("Record.Transport == \"Bridge\""),
		"Vine Policy_Of must stay transport-neutral for VineGRPCWeb"
	);

	let Policy_Enum = std::fs::read_to_string(
		Root.join("../Vine/Configuration/Source/Route/Transport.rs"),
	)
	.expect("read Vine Transport.rs");

	assert!(
		Policy_Enum.contains("pub enum Enum") && !Policy_Enum.contains("VineGRPCWeb"),
		"Vine policy enum must not add a VineGRPCWeb transport variant"
	);

	let Wind = std::fs::read_to_string(
		Root.join("../Wind/Source/Configuration/Route/Dimension/TransportValue.ts"),
	)
	.expect("read Wind TransportValue.ts");

	assert!(
		Wind.contains("\"VineGRPC\"") && Wind.contains("\"VineGRPCWeb\""),
		"Wind TransportValue must carry VineGRPC and VineGRPCWeb"
	);

	let Wind_Validate = std::fs::read_to_string(
		Root.join("../Wind/Source/Configuration/Route/Validate/ValidateRoute.ts"),
	)
	.expect("read Wind ValidateRoute.ts");

	assert!(
		Wind_Validate.contains("export default") && Wind_Validate.contains("VineGRPCWeb"),
		"Wind ValidateRoute must validate VineGRPCWeb"
	);

	let Cocoon = std::fs::read_to_string(
		Root.join("../Cocoon/Source/Configuration/Route/Function/RouteFromEnv.ts"),
	)
	.expect("read Cocoon RouteFromEnv.ts");

	assert!(
		Cocoon.contains("LandTransport"),
		"Cocoon RouteFromEnv must parse the LandTransport record value"
	);

	let Cocoon_Policy = std::fs::read_to_string(
		Root.join("../Cocoon/Source/Configuration/Route/Function/PolicyOf.ts"),
	)
	.expect("read Cocoon PolicyOf.ts");

	assert!(
		Cocoon_Policy.contains("export default")
			&& Cocoon_Policy.contains("Record.Transport === \"Bridge\""),
		"Cocoon PolicyOf must stay transport-neutral for VineGRPCWeb"
	);
}
