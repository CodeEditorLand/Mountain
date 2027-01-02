//! # MountainComposition::Tauri::Asset_Proactor::Handle::Cancel: cancel one live job by its job id

impl super::Struct {
	/// Cancel one live job by its job id; `false` when the id is not a live
	/// cancellable job.
	///
	/// # Errors
	///
	/// Returns a closed-session message when the actor is gone.
	pub async fn Cancel(&self, Job: u64) -> Result<bool, String> {
		let (Reply, Response) = oneshot::channel();

		self.Inner
			.Actor
			.send(Command::Cancel { Job, Reply })
			.await
			.map_err(|_| String::from("asset proactor is closed"))?;

		Response
			.await
			.map_err(|_| String::from("asset proactor dropped the request"))
	}
}

use tokio::sync::oneshot;

use crate::Tauri::Asset_Proactor::Protocol::Command::Enum as Command;
