use super::*;

impl Struct {

	/// Create a new WindAdvancedSync instance
	pub fn new(runtime:Arc<ApplicationRunTime>) -> Self { New::Fn(runtime) }
}
