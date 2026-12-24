use super::*;

impl Struct {

	/// Removes the handle from the active map.
	pub async fn ReleaseConnection(&self, Handle:ConnectionHandle) {
		self.ActiveConnection.remove(&Handle.id);
	}
}
