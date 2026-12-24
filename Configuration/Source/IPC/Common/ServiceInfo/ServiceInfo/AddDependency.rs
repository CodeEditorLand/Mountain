use super::*;

impl Struct {

	/// Append one dependency name to `Dependencies`.
	pub fn AddDependency(&mut self, Dependency:impl Into<String>) {
		self.Dependencies.push(Dependency.into());
	}
}
