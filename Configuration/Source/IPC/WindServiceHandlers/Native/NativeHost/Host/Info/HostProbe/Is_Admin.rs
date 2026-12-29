//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Info::HostProbe::Is_Admin::Fn: Is_Admin

/// `nativeHost:isAdmin`: on Unix whether the process runs as root (`id -u` ==
/// 0); on Windows whether the current token is a member of the built-in
/// Administrators group (`IsUserAnAdmin`); `false` elsewhere.
pub fn Fn() -> Result<Value, String> {
	#[cfg(unix)]
	{
		match Hosted::Process::Run::Block(
			&Hosted::Process::Specification::New("id")
				.With_Arguments(["-u"]),
			&Hosted::Process::Cancellation::New(),
		) {
			Ok(Output) => {
				Ok(json!(Output.Stdout.Text().trim() == "0"))
			},

			Err(_) => Ok(json!(false)),
		}
	}

	#[cfg(target_os = "windows")]
	{
		#[link(name = "shell32")]
		unsafe extern "system" {
			fn IsUserAnAdmin() -> i32;
		}

		Ok(json!(unsafe { IsUserAnAdmin() } != 0))
	}

	#[cfg(not(any(unix, target_os = "windows")))]
	{
		Ok(json!(false))
	}
}

use serde_json::{Value, json};
