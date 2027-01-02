//! # LibraryMountain::Environment::Runtime::TerminalProvider::Contract::ImplTerminalProvider: TerminalDataEvent: borrowed `sky://terminal/data` payload for the Reactor fan-out path
//!
//! ## Hierarchy
//!
//! - `Lifecycle`: the trait methods that create, feed, dispose, show, hide,
//!   query the process id of and resize a terminal session.
//! - `Registration`: the `RegisterTerminal*Provider` trait methods.
//! - `CommandLine`: `HasCommandArguments` and `SplitShellCommandLine`.
//! - `IsStockTerminalOwner`: the stock-renderer owner gate for terminal
//!   lifecycle and shell-integration notifications.
//! - `TerminalProcessDataPayload`: the borrowed Cocoon process-data payload
//!   (`ReactorTerminalFanout`).
//! - `TerminalProviderTrait`: the single
//!   `Common::Services::Surface::Terminal::Provider::TerminalProviderTrait`
//!   implementation for `MountainEnvironment`; each method delegates to one
//!   nameless `Fn` leaf in the category that owns the method.
//! - `TerminalDataEvent`: the borrowed `sky://terminal/data` payload
//!   (`ReactorTerminalFanout`).
//! - `Test`: one leaf per unit test.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

// Terminal profile resolution lives in `Environment::Terminal::Profiles` and
// environment-variable management in `TerminalEnvironmentCollection`; this
// provider consumes both at launch. Implemented below: PTY spawn with shell
// integration (OSC 633), env inheritance + collection application,
// per-terminal launch `env` overrides (set/remove), input/output/exit tasks,
// replay buffer, output gating until `localPty:start` for `createProcess`
// terminals, resize (PtySize), explicit child termination on dispose and exit
// notification. Renderer-owned concerns (colour schemes, bell / visual
// notifications, in-pane search, tab + split-view, font config) and OS-process
// concerns not modelled here (crash reconnect, process tree) stay outside this
// provider.

pub mod Lifecycle;

pub mod Registration;

pub mod CommandLine;

pub mod IsStockTerminalOwner;

pub mod TerminalProcessDataPayload;

pub mod TerminalProviderTrait;

/// TerminalDataEvent: borrowed `sky://terminal/data` payload for the Reactor
/// fan-out path.
#[cfg(feature = "ReactorTerminalFanout")]
mod TerminalDataEvent;

#[cfg(test)]
mod Test;
