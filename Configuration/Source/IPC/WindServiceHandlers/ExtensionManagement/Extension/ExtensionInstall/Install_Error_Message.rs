//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extension::ExtensionInstall::Install_Error_Message: map an InstallError to the IPC error string

/// Formats an `InstallError::ContractInstallError` returned by the install step as the
/// `Err(String)` the `extensions:install` handler returns.
///
/// Every new signature variant is routed through `Signature_Error_Message::Fn`
/// so it keeps its actionable guidance even if an install step surfaces one;
/// all other failures keep the existing `extensions:install failed: ...` shape.
pub(super) fn Fn(Error:&InstallError::ContractInstallError) -> String {

	match Error {
		InstallError::ContractInstallError::SignatureArchiveRequired(_)

		| InstallError::ContractInstallError::SignatureArchiveInvalid(_)

		| InstallError::ContractInstallError::SignatureManifestMissing(_)

		| InstallError::ContractInstallError::SignatureManifestInvalid(_)

		| InstallError::ContractInstallError::SignatureMissing(_)

		| InstallError::ContractInstallError::SignatureInvalid(_)

		| InstallError::ContractInstallError::SignatureUnsupported(_)

		| InstallError::ContractInstallError::SignaturePackageMismatch(_)

		| InstallError::ContractInstallError::SignatureEntryMissing(_)

		| InstallError::ContractInstallError::SignatureEntryTampered(_)

		| InstallError::ContractInstallError::SignatureEntryUnlisted(_)

		| InstallError::ContractInstallError::SignatureUntrusted(_) => {
			Signature_Error_Message::Fn(Error)
		},

		_ => format!("extensions:install failed: {Error}"),
	}
}

use crate::ExtensionManagement::VSIXInstaller::Contract::InstallError;

use super::Signature_Error_Message;
