#[cfg(any(feature = "DevLog", feature = "Telemetry"))]
pub mod InitEager;

#[cfg(feature = "DevLog")]
#[path = "Sink/WriteToFile.rs"]
pub mod WriteToFile;

#[cfg(not(feature = "DevLog"))]
#[path = "Sink/WriteToFileStub.rs"]
pub mod WriteToFile;
