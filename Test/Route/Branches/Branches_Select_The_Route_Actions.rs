//! # LibraryMountain::Test::Route::Branches::Branches_Select_The_Route_Actions: Branches_Select_The_Route_Actions

#[test]
fn Fn() {
	let Server = Lookup::Preset::Fn("Server").expect("server");

	assert!(Route::Branch::Predicate::Server_Branch::Fn(&Server));

	assert!(!Route::Branch::Predicate::Uses_Shims::Fn(&Server));

	assert!(!Route::Branch::Predicate::Spawns_Cocoon::Fn(&Server));

	assert!(!Route::Branch::Predicate::Uses_Localhost::Fn(&Server));

	assert!(!Route::Branch::Predicate::Embedded_Branch::Fn(&Server));

	let Static = Lookup::Preset::Fn("Static").expect("static");

	assert!(!Route::Branch::Predicate::Server_Branch::Fn(&Static));

	assert!(Route::Branch::Predicate::Uses_Shims::Fn(&Static));

	assert!(!Route::Branch::Predicate::Spawns_Cocoon::Fn(&Static));

	assert!(Route::Branch::Predicate::Uses_Localhost::Fn(&Static));

	let Sidecar = Lookup::Preset::Fn("Sidecar").expect("sidecar");

	assert!(Route::Branch::Predicate::Uses_Shims::Fn(&Sidecar));

	assert!(Route::Branch::Predicate::Spawns_Cocoon::Fn(&Sidecar));

	assert!(Route::Branch::Predicate::Uses_Localhost::Fn(&Sidecar));

	let Embedded = Lookup::Preset::Fn("Embedded").expect("embedded");

	assert!(Route::Branch::Predicate::Embedded_Branch::Fn(&Embedded));

	assert!(Route::Branch::Predicate::Spawns_Cocoon::Fn(&Embedded));

	assert!(!Route::Branch::Predicate::Uses_Localhost::Fn(&Embedded));

	let Minimal = Lookup::Preset::Fn("Minimal").expect("minimal");

	assert!(Route::Branch::Predicate::Embedded_Branch::Fn(&Minimal));

	assert!(!Route::Branch::Predicate::Spawns_Cocoon::Fn(&Minimal));

	assert!(!Route::Branch::Predicate::Uses_Localhost::Fn(&Minimal));

	let IPC = Lookup::Preset::Fn("IPC").expect("ipc");

	assert!(Route::Branch::Predicate::Spawns_Cocoon::Fn(&IPC));

	assert_eq!(
		IPC.Transport,
		Transport::Enum::DimensionTransportEnum::TauriChannel
	);

	let Headless = Lookup::Preset::Fn("Headless").expect("headless");

	assert!(!Route::Branch::Predicate::Uses_Shims::Fn(&Headless));

	assert!(Route::Branch::Predicate::Spawns_Cocoon::Fn(&Headless));

	assert!(!Route::Branch::Predicate::Uses_Localhost::Fn(&Headless));

	let Remote = Lookup::Preset::Fn("Remote").expect("remote");

	assert!(!Route::Branch::Predicate::Uses_Shims::Fn(&Remote));

	assert!(!Route::Branch::Predicate::Spawns_Cocoon::Fn(&Remote));

	assert!(!Route::Branch::Predicate::Uses_Localhost::Fn(&Remote));

	let Worker = Lookup::Preset::Fn("Worker").expect("worker");

	assert!(Route::Branch::Predicate::Uses_Shims::Fn(&Worker));

	assert!(!Route::Branch::Predicate::Spawns_Cocoon::Fn(&Worker));
}

use LibraryMountain::Route::{
	self,
	Dimension::{ExtensionHost, Shell, Transport, Workbench},
	Lookup::{self, Overlay_Route, Preset, Profile_Route},
	Resolution::{self, From_Pairs, Validate},
	URL::{self, Initial_URL, Initial_URL_With_Dev},
};

use crate::Support::Find::Fn as Find;
