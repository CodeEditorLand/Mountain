use super::*;

impl Struct {

	/// Number of in-flight `Promise` requests.
	pub fn Active_Promise_Count(&self) -> usize { self.Active_Promises.len() }
}
