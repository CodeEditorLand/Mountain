//! # MountainComposition::Tauri::Asset_Proactor::Entry::Materialize_Sync: run one materialization through a fresh proactor session on a current-thread runtime

/// Run one materialization through a fresh proactor session on a
/// current-thread runtime, for the synchronous build-script/CLI caller
/// (`Materialize_Static_Application_At::Fn`).
///
/// Returns `None` when already inside a Tokio runtime (a blocking runtime
/// cannot be started from inside one) or when the runtime cannot be built, so
/// the caller falls back to the synchronous loop. Returns `Some(Outcome)`
/// otherwise, with the same success/error contract as the synchronous loop.
pub fn Fn(
	Base: &Path,
) -> Option<Result<(), Box<dyn std::error::Error>>> {
	if Hosted::Execution::Runtime::Available() {
		return None;
	}

	let Runtime = match Hosted::Execution::Runtime::Current_Thread() {
		Ok(Runtime) => Runtime,

		Err(_) => return None,
	};

	Some(Hosted::Execution::Runtime::Block_On_Owned(&Runtime, async {
		let Handle = Start(Options::From_Env(), |_| {});

		match Handle.Materialize(Base).await {
			Ok(_Report) => Ok(()),

			Err(Failure) => Err(Box::<dyn std::error::Error>::from(Failure)),
		}
	}))
}

use std::path::Path;

use crate::Tauri::Asset_Proactor::Entry::Start::Fn as Start;
use crate::Tauri::Asset_Proactor::View::Options::Struct as Options;
