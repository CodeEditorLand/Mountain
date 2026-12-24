//! # CreateEffectForRequest::MainThread::Families::MainThreadServices::Support::Power::Probes: OS power probes
//!
//! ## Contract
//!
//! - `SystemIdleSeconds::Fn() -> u64`: idle seconds since the last user input
//!   event (Windows `GetLastInputInfo`/`GetTickCount`; zero elsewhere).
//! - `IsOnBatteryPower::Fn() -> bool`: whether the host runs on battery
//!   (Windows `GetSystemPowerStatus`; false elsewhere).
//! - `CurrentThermalState::Fn() -> &'static str`: hottest readable sensor
//!   mapped to `nominal`/`fair`/`serious`/`critical`, or `unknown`.
//! - `IsScreenLocked::Fn() -> bool`: whether the interactive desktop is locked
//!   (Windows `OpenInputDesktop`/`CloseDesktop`; false elsewhere).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each probe.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// OS idle seconds probe.
pub mod SystemIdleSeconds;

/// Battery-power probe.
pub mod IsOnBatteryPower;

/// Thermal-state probe.
pub mod CurrentThermalState;

/// Screen-lock probe.
pub mod IsScreenLocked;
