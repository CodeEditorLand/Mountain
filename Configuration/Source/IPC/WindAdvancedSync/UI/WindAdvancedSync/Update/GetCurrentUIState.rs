use super::*;

impl Struct {

	/// Get UI state
	pub async fn GetCurrentUIState(&self) -> UIStateSynchronization {
		self.GetUIState().await
	}
}
