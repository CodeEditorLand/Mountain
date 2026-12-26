//! # LibraryMountain::IPC::ReactorCommands::Test: ReactorCommands unit tests
//!
//! Leaves: `DecodeAcceptsStringAndUriPaths`, `DecodeMissingPathErrors`,
//! `DecodeMutatingArgs`, `DecodeUnsupportedWireIsNone`,
//! `DecodeWriteFileContent`, `DecodeCodecParity` (runs with and without
//! `ReactorCodecs`), `DecodeCodecValidation` (`ReactorCodecs`: schema-derived
//! validation wired into decode), `DescriptorsMatchChannels`,
//! `DispatchConcurrentCompletions`, `DispatchContextThreading`,
//! `DispatchCopyMatchesHandler`, `DispatchDeleteMatchesHandler`,
//! `DispatchExistsMatchesHandler`, `DispatchMkdirMatchesHandler`,
//! `DispatchRenameMatchesHandler`, `DispatchReaddirMatchesHandler`,
//! `DispatchReadFileMatchesHandler`, `DispatchRealpathMatchesHandler`,
//! `DispatchStatMatchesHandler`, `DispatchWriteFileMatchesHandler`,
//! `PlanCapabilitiesCovered`, `PlanCoverageNamesMissingCapabilities`,
//! `PlanDegradedFallbackIsStructured`, `PlanLegacyFallbackFallsThrough`,
//! `PlanUnavailableReturnsStructuredError`, `ProactorOrdersCompletions` and the
//! `Support` temp-directory helper.

mod DecodeAcceptsStringAndUriPaths;

#[cfg(feature = "ReactorCodecs")]
mod DecodeCodecValidation;

mod DecodeCodecParity;

mod DecodeMissingPathErrors;

mod DecodeMutatingArgs;

mod DecodeUnsupportedWireIsNone;

mod DecodeWriteFileContent;

mod DescriptorsMatchChannels;

mod DispatchConcurrentCompletions;

mod DispatchContextThreading;

mod DispatchCopyMatchesHandler;

mod DispatchDeleteMatchesHandler;

mod DispatchExistsMatchesHandler;

mod DispatchMkdirMatchesHandler;

mod DispatchReaddirMatchesHandler;

mod DispatchRenameMatchesHandler;

mod DispatchReadFileMatchesHandler;

mod DispatchRealpathMatchesHandler;

mod DispatchStatMatchesHandler;

mod DispatchWriteFileMatchesHandler;

mod PlanCapabilitiesCovered;

mod PlanCoverageNamesMissingCapabilities;

mod PlanDegradedFallbackIsStructured;

mod PlanLegacyFallbackFallsThrough;

mod PlanUnavailableReturnsStructuredError;

mod ProactorOrdersCompletions;

mod Support;
