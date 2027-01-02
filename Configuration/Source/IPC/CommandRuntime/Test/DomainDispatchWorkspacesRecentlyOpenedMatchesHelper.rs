//! # LibraryMountain::IPC::CommandRuntime::Test::DomainDispatchWorkspacesRecentlyOpenedMatchesHelper: recently-opened read parity

#[test]
fn Fn() {
	super::Support::Run(async {
		use serde_json::json;

		use crate::IPC::WindServiceHandlers::Shared::Utilities::Path::RecentlyOpened::Read::Fn as ReadRecentlyOpened;

		use super::super::Dispatch;

		use Store::Foundation::Vocabulary::IPC as Wire;

		let Direct = ReadRecentlyOpened();

		assert!(Direct.is_ok());

		let Fast = Dispatch::Try::Fn::<Slice::Domain>(
			Wire::IPC::Workspaces::Get_Recently_Opened::Const,
			&[],
		)
		.await;

		assert_eq!(Fast, Some(Direct));

		// Extra arguments are ignored, matching the native router row.
		let Again = Dispatch::Try::Fn::<Slice::Domain>(
			Wire::IPC::Workspaces::Get_Recently_Opened::Const,
			&[json!("ignored")],
		)
		.await;

		assert_eq!(Again, Fast);
	});
}

use crate::IPC::CommandRuntime::Slice;