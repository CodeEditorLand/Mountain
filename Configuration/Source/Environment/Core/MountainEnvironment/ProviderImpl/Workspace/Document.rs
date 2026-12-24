//! # LibraryMountain::Environment::Core::MountainEnvironment::ProviderImpl::Workspace::Document: document and filesystem trait implementations
//!
//! Router for the document, filesystem, reader, writer, watcher and search
//! trait implementations; each child owns one trait implementation.

#[path = "ImplProvider_DocumentProviderTrait.rs"]
pub mod ImplProvider_DocumentProviderTrait;

#[path = "ImplProvider_FileSystemProviderTrait.rs"]
pub mod ImplProvider_FileSystemProviderTrait;

#[path = "ImplProvider_ReaderTrait.rs"]
pub mod ImplProvider_ReaderTrait;

#[path = "ImplProvider_WriterTrait.rs"]
pub mod ImplProvider_WriterTrait;

#[path = "ImplProvider_WatcherTrait.rs"]
pub mod ImplProvider_WatcherTrait;

#[path = "ImplProvider_SearchTrait.rs"]
pub mod ImplProvider_SearchTrait;
