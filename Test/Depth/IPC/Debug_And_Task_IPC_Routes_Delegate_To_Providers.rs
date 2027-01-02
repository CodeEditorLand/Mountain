//! # LibraryMountain::Test::Depth::IPC::Debug_And_Task_IPC_Routes_Delegate_To_Providers: generated debug ownership-gate behavior
//!
//! ## Contract
//!
//! - `Admit_Owner` admits the generated
//!   `MainThreadProtocol:MainThreadDebugServiceShape.$startDebugging` row for
//!   its `StockRenderer` descriptor owner and refuses a foreign `Mountain`
//!   owner.
//! - `Owner_Gate` for `StockRenderer` admits `StockRenderer` and refuses
//!   `Mountain` through `Common::Surface::Runtime::OwnerGate::Admit`.

#[test]
fn Fn() {
	let DebugRow =
		"MainThreadProtocol:MainThreadDebugServiceShape.$startDebugging";

	assert!(
		LibraryMountain::Generated_Transport_SurfaceDescriptor::Admit_Owner(
			DebugRow,
			"StockRenderer"
		)
		.is_ok(),
		"the generated SurfaceDescriptor debug row admits its descriptor owner"
	);

	assert!(
		LibraryMountain::Generated_Transport_SurfaceDescriptor::Admit_Owner(
			DebugRow, "Mountain"
		)
		.is_err(),
		"a foreign owner is refused by the generated debug descriptor gate"
	);

	let StockGate =
		LibraryMountain::Generated_Transport_SurfaceDescriptor::Owner_Gate(
			"StockRenderer",
		);

	assert!(
		Common::Surface::Runtime::OwnerGate::Admit(&StockGate, "StockRenderer")
			.is_ok()
	);

	assert!(
		Common::Surface::Runtime::OwnerGate::Admit(&StockGate, "Mountain")
			.is_err()
	);
}