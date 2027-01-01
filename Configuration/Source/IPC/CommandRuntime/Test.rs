//! # LibraryMountain::IPC::CommandRuntime::Test: CommandRuntime unit tests
//!
//! ## Contract
//!
//! - File-slice tests are compiled only with `ReactorCommands`; domain-slice
//!   tests only with `ReactorDomainCommands`; the shared `Proactor` tests and
//!   the shared `Support` runtime are compiled with either feature.
//! - `Support::Run` drives every async test on one long-lived shared Tokio
//!   runtime so the lazy process-wide `Runtime::Handle` proactor stays alive;
//!   `Support::Fn(tag)` creates a unique temporary directory per call.
//!
//! ## Limits
//!
//! - Tests never construct `ExecutionContext::Struct::Create` (no Tauri
//!   `AppHandle` or `ApplicationRunTime`); runtime-dependent rows are checked
//!   through detached fall-through, decode and plan behavior.

mod ProactorCompletionFulfilsReply;

mod ProactorOrdersCompletions;

mod Support;

#[cfg(feature = "ReactorCommands")]
mod FileDecodeAcceptsStringAndURIPaths;

#[cfg(all(feature = "ReactorCommands", feature = "ReactorCodecs"))]
mod FileDecodeCodecValidation;

#[cfg(feature = "ReactorCommands")]
mod FileDecodeCodecParity;

#[cfg(feature = "ReactorCommands")]
mod FileDecodeMissingPathErrors;

#[cfg(feature = "ReactorCommands")]
mod FileDecodeMutatingArgs;

#[cfg(feature = "ReactorCommands")]
mod FileDecodeUnsupportedWireIsNone;

#[cfg(feature = "ReactorCommands")]
mod FileDecodeWriteFileContent;

#[cfg(feature = "ReactorCommands")]
mod FileDescriptorsMatchChannels;

#[cfg(feature = "ReactorCommands")]
mod FileDispatchConcurrentCompletions;

#[cfg(feature = "ReactorCommands")]
mod FileDispatchContextThreading;

#[cfg(feature = "ReactorCommands")]
mod FileDispatchCopyMatchesHandler;

#[cfg(feature = "ReactorCommands")]
mod FileDispatchDeleteMatchesHandler;

#[cfg(feature = "ReactorCommands")]
mod FileDispatchExistsMatchesHandler;

#[cfg(feature = "ReactorCommands")]
mod FileDispatchMkdirMatchesHandler;

#[cfg(feature = "ReactorCommands")]
mod FileDispatchRenameMatchesHandler;

#[cfg(feature = "ReactorCommands")]
mod FileDispatchReaddirMatchesHandler;

#[cfg(feature = "ReactorCommands")]
mod FileDispatchReadFileMatchesHandler;

#[cfg(feature = "ReactorCommands")]
mod FileDispatchRealpathMatchesHandler;

#[cfg(feature = "ReactorCommands")]
mod FileDispatchStatMatchesHandler;

#[cfg(feature = "ReactorCommands")]
mod FileDispatchWriteFileMatchesHandler;

#[cfg(feature = "ReactorCommands")]
mod FilePlanCapabilitiesCovered;

#[cfg(feature = "ReactorCommands")]
mod FilePlanCoverageNamesMissingCapabilities;

#[cfg(feature = "ReactorCommands")]
mod FilePlanDegradedFallbackIsStructured;

#[cfg(feature = "ReactorCommands")]
mod FilePlanLegacyFallbackFallsThrough;

#[cfg(feature = "ReactorCommands")]
mod FilePlanUnavailableReturnsStructuredError;

#[cfg(feature = "ReactorDomainCommands")]
mod DomainDecodeRuntimeContextCommands;

#[cfg(feature = "ReactorDomainCommands")]
mod DomainDecodeTerminalCommands;

#[cfg(feature = "ReactorDomainCommands")]
mod DomainDecodeTypedCommands;

#[cfg(feature = "ReactorDomainCommands")]
mod DomainDescriptorsMatchChannels;

#[cfg(feature = "ReactorDomainCommands")]
mod DomainDispatchAcksMatchHandlers;

#[cfg(feature = "ReactorDomainCommands")]
mod DomainDispatchConcurrentCompletions;

#[cfg(feature = "ReactorDomainCommands")]
mod DomainDispatchContextThreading;

#[cfg(feature = "ReactorDomainCommands")]
mod DomainDispatchEnvironmentGetMatchesHandler;

#[cfg(feature = "ReactorDomainCommands")]
mod DomainDispatchRuntimeContextRequired;

#[cfg(feature = "ReactorDomainCommands")]
mod DomainDispatchTerminalStaticMatchesHandlers;

#[cfg(feature = "ReactorDomainCommands")]
mod DomainDispatchUnknownWireIsNone;

#[cfg(feature = "ReactorDomainCommands")]
mod DomainDispatchWorkspacesRecentlyOpenedMatchesHelper;

#[cfg(feature = "ReactorDomainCommands")]
mod DomainPlanCapabilitiesCovered;

#[cfg(feature = "ReactorDomainCommands")]
mod DomainPlanLegacyFallbackFallsThrough;

#[cfg(feature = "ReactorDomainCommands")]
mod DomainPlanUnavailableReturnsStructuredError;

#[cfg(feature = "ReactorDomainCommands")]
mod DomainRemainingCommands;
