//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extension::ExtensionInstall::Install_Error_Message: map an InstallError to the IPC error string

/// Formats an `InstallError::Enum` returned by the install step as the
/// `Err(String)` the `extensions:install` handler returns.
///
/// Every new signature variant is routed through `Signature_Error_Message::Fn`
/// so it keeps its actionable guidance even if an install step surfaces one;
/// all other failures keep the existing `extensions:install failed: ...` shape.
pub(super) fn Fn(Error:&InstallError::Enum) -> String {

	match Error {
		InstallError::Enum::SignatureArchiveRequired(_)

		| InstallError::Enum::SignatureArchiveInvalid(_)

		| InstallError::Enum::SignatureManifestMissing(_)

		| InstallError::Enum::SignatureManifestInvalid(_)

		| InstallError::Enum::SignatureMissing(_)

		| InstallError::Enum::SignatureInvalid(_)

		| InstallError::Enum::SignatureUnsupported(_)

		| InstallError::Enum::SignaturePackageMismatch(_)

		| InstallError::Enum::SignatureEntryMissing(_)

		| InstallError::Enum::SignatureEntryTampered(_)

		| InstallError::Enum::SignatureEntryUnlisted(_)

		| InstallError::Enum::SignatureUntrusted(_) => {
			Signature_Error_Message::Fn(Error)
		},

		_ => format!("extensions:install failed: {Error}"),
	}
}

use crate::ExtensionManagement::VSIXInstaller::Contract::InstallError;

use super::Signature_Error_Message;
