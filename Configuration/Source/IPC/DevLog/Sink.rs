//! # LibraryMountain::IPC::DevLog::Sink: dev-log session file sink and eager initialization

#[cfg(any(feature = "DevLog", feature = "Telemetry"))]
#[path = "Sink/InitEager.rs"]
pub mod InitEager;

#[cfg(feature = "DevLog")]
#[path = "Sink/WriteToFile.rs"]
pub mod WriteToFile;

#[cfg(not(feature = "DevLog"))]
#[path = "Sink/WriteToFileStub.rs"]
pub mod WriteToFile;
