//! # LibraryAir::Plugins::Runtime::PluginSandbox::Policy: pure sandbox policy
//!
//! ## Contract
//!
//! - `MemoryBytes::Fn(<MB>) -> Option<usize>`: `Some(MB * 1024 * 1024)`
//!   saturating at `usize::MAX`, `None` for an absent cap.
//! - `CPURate::Fn(<Percent>) -> Option<u32>`: Windows `CpuRate` in hundredths
//!   of a percent (`10.0 -> 1000`, `100.0 -> 10000`), clamped to `1..=10000`;
//!   `None` for an absent, non-finite or non-positive cap.
//! - `Timeout::Fn(<Seconds>) -> Option<Duration>`: wall-clock lifetime cap.
//! - `WindowsLimits::Fn(&Config) -> Option<Struct>`: Job Object limit flags,
//!   memory limits, CPU rate and timeout; `None` when the sandbox is disabled.
//!   `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` and
//!   `JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION` are always set and the
//!   breakaway flags are never set.
//! - `MacosProfile::Fn(<MainExecutable>, &Config) -> Result<Option<String>>`:
//!   `sandbox-exec` SBPL profile text; `None` when the sandbox is disabled.
//! - None of these functions touches the OS, so all of them are unit-testable
//!   on any host.
//!
//! ## Limits
//!
//! - `WindowsLimits` and `MacosProfile` compute values only; the OS calls live
//!   in the Hosted owners: `Hosted::Process` (the command builder and the owned
//!   lease watcher apply the sandbox fields of `Specification`) and
//!   `Hosted::Platform::Process::Ownership` (the owned lease creates and
//!   assigns the Windows Job Object from the limits `Attach::Fn` maps).
//! - `CPURate` cannot express a cap below 0.01 % (`1`) or above 100 %
//!   (`10000`).
//! - `MemoryBytes` returns bytes as `usize`; on a 32-bit host a cap above
//!   `usize::MAX` bytes saturates to `usize::MAX` instead of failing.
//! - `MacosProfile` refuses paths containing control characters and escapes `\`
//!   and `"`; it does not canonicalise paths.

pub mod MemoryBytes;

pub mod CPURate;

pub mod Timeout;

pub mod WindowsLimits;

pub mod MacosProfile;
