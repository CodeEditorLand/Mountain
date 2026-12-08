//! Sky-emit notification handlers.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod DisposeStatusBarItem;

pub mod OnDidReceiveMessage;

pub mod OpenExternal;

pub mod OutputAppend;

pub mod OutputAppendLine;

pub mod OutputClear;

pub mod OutputCreate;

pub mod OutputDispose;

pub mod OutputShow;

pub mod ProgressComplete;

pub mod ProgressStart;

pub mod ProgressUpdate;

pub mod SetLanguageConfiguration;

pub mod SetStatusBarText;

pub mod WebviewDispose;

pub mod WebviewPostMessage;
