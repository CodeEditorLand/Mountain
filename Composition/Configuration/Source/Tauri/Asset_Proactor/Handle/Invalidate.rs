//! # MountainComposition::Tauri::Asset_Proactor::Handle::Invalidate: supersede every live job and return the new generation

impl super::Struct {
	/// Supersede every live job and in-flight operation and return the new
	/// session generation.
	///
	/// # Errors
	///
	/// Returns a closed-session message when the actor is gone.
	pub async fn Invalidate(&self) -> Result<u64, String> {
		let (Reply, Response) = oneshot::channel();

		self.Inner
			.Actor
			.send(Command::Invalidate { Reply })
			.await
			.map_err(|_| String::from("asset proactor is closed"))?;

		Response
			.await
			.map_err(|_| String::from("asset proactor dropped the request"))
	}
}

use tokio::sync::oneshot;

use crate::Tauri::Asset_Proactor::Protocol::Command::Enum as Command;
