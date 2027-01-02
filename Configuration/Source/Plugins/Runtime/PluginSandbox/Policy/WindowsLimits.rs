//! # LibraryAir::Plugins::Runtime::PluginSandbox::Policy::WindowsLimits: kills every process in the job when the last job handle closes (`JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`)

use std::time::Duration;

use crate::Plugins::Runtime::{
	PluginSandbox::Policy::{CPURate, MemoryBytes, Timeout},
	PluginSandboxConfig::PluginSandboxConfiguration as PluginSandboxConfig,
};

/// Kills every process in the job when the last job handle closes
/// (`JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`).
pub const JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE: u32 = 0x2000;

/// Terminates a process on an unhandled exception instead of showing a crash
/// dialog (`JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION`).
pub const JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION: u32 = 0x400;

/// Caps the committed memory of each process in the job
/// (`JOB_OBJECT_LIMIT_PROCESS_MEMORY`).
pub const JOB_OBJECT_LIMIT_PROCESS_MEMORY: u32 = 0x100;

/// Caps the total committed memory of the job
/// (`JOB_OBJECT_LIMIT_JOB_MEMORY`).
pub const JOB_OBJECT_LIMIT_JOB_MEMORY: u32 = 0x200;

/// Would let a child process break away from the job
/// (`JOB_OBJECT_LIMIT_BREAKAWAY_OK`); never set by `Fn`.
pub const JOB_OBJECT_LIMIT_BREAKAWAY_OK: u32 = 0x800;

/// Would let a child process silently break away from the job
/// (`JOB_OBJECT_LIMIT_SILENT_BREAKAWAY_OK`); never set by `Fn`.
pub const JOB_OBJECT_LIMIT_SILENT_BREAKAWAY_OK: u32 = 0x1000;

/// Windows Job Object limits derived from a sandbox config.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PolicyWindowsLimits {
	/// `JOBOBJECT_BASIC_LIMIT_INFORMATION.LimitFlags`.
	pub LimitFlags: u32,

	/// Per-process committed memory cap in bytes; `0` when uncapped.
	pub ProcessMemoryLimit: usize,

	/// Job-wide committed memory cap in bytes; `0` when uncapped.
	pub JobMemoryLimit: usize,

	/// `JOBOBJECT_CPU_RATE_CONTROL_INFORMATION.CpuRate` in hundredths of a
	/// percent; `None` when no CPU cap is configured.
	pub CPURate: Option<u32>,

	/// Wall-clock lifetime cap enforced by the host timer; `None` when
	/// unbounded.
	pub Timeout: Option<Duration>,
}

/// Derive the Windows Job Object limits from `config`; `None` when the
/// sandbox is disabled.
///
/// `KILL_ON_JOB_CLOSE` and `DIE_ON_UNHANDLED_EXCEPTION` are always set.
/// `PROCESS_MEMORY` and `JOB_MEMORY` (with both byte limits) are set when
/// `MaxMemoryMb` is `Some`. The breakaway flags are never set, so child
/// processes stay in the job.
pub fn Fn(config: &PluginSandboxConfig) -> Option<PolicyWindowsLimits> {
	if !config.enabled {
		return None;
	}

	let Memory = MemoryBytes::Fn(config.MaxMemoryMb);

	let mut LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE
		| JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION;

	if Memory.is_some() {
		LimitFlags |=
			JOB_OBJECT_LIMIT_PROCESS_MEMORY | JOB_OBJECT_LIMIT_JOB_MEMORY;
	}

	Some(PolicyWindowsLimits {
		LimitFlags,

		ProcessMemoryLimit: Memory.unwrap_or(0),

		JobMemoryLimit: Memory.unwrap_or(0),

		CPURate: CPURate::Fn(config.MaxCPUPercent),

		Timeout: Timeout::Fn(config.TimeoutSecs),
	})
}
