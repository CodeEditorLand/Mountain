//! # LibraryMountain::IPC::DevLog::Macro::Stub: product/release build: no dev logging exists at all - the macro expands to `()`, so no format string, argument evaluation, stderr write or

/// Product/release build: no dev logging exists at all - the macro expands to
/// `()`, so no format string, argument evaluation, stderr write or file sink
/// survives compilation while expression-position call sites stay valid.
#[macro_export]
macro_rules! dev_log {
	($Tag:expr, $($Argument:tt)*) => {
		()
	};
}
