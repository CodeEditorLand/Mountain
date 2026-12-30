//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Encryption::Available: `IEncryptionService.isEncryptionAvailable`

/// Answers whether the machine-bound encryption key can be derived.
///
/// Matches upstream `ICommonEncryptionService.isEncryptionAvailable`
/// (`Dependency/Microsoft/Dependency/Editor/src/vs/platform/encryption/
/// common/encryptionService.ts:17-26`): true when the host key backing exists
/// and can be derived. The derivation result (success or failure) is cached
/// for the process lifetime by `Key::Dispatch::Fn`.
pub fn Fn() -> bool { super::Key::Dispatch::Fn::Fn().is_ok() }
