//! # TrackTest::Support::Fixture::Dispatcher: a dispatcher whose only step is one macro invocation.

/// A dispatcher whose only step is one macro invocation.
pub(crate) fn Fn(Step:&str) -> String {

	format!(
		"pub fn Fn<R:Runtime>(MethodName:&str, Parameters:Value) -> \
		 Result<MappedEffect, String> {{\n	{Step}\n\n	Err(String::new())\n}}\n"
	)
}
