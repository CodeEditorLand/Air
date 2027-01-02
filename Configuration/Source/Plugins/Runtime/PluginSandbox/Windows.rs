//! # LibraryAir::Plugins::Runtime::PluginSandbox::Windows: Windows Job Object enforcement for a spawned plugin child process
//!
//! Windows Job Object enforcement for a spawned plugin child process.
//!
//! Raw `kernel32` imports are declared here because the `windows` crate
//! dependency in `Element/Air/Cargo.toml` enables only
//! `Win32_Storage_FileSystem`, and this module may not edit the manifest.
//! Struct layouts and constants mirror the Windows SDK
//! (`JOBOBJECT_BASIC_LIMIT_INFORMATION`, `IO_COUNTERS`,
//! `JOBOBJECT_EXTENDED_LIMIT_INFORMATION`,
//! `JOBOBJECT_CPU_RATE_CONTROL_INFORMATION`).

use core::ffi::c_void;

use crate::{
	AirError,
	Plugins::Runtime::{
		PluginSandbox::Policy::WindowsLimits,
		PluginSandboxConfig::PluginSandboxConfiguration as PluginSandboxConfig,
	},
	Result,
};

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct BasicLimitInformation {
	PerProcessUserTimeLimit: i64,

	PerJobUserTimeLimit: i64,

	LimitFlags: u32,

	MinimumWorkingSetSize: usize,

	MaximumWorkingSetSize: usize,

	ActiveProcessLimit: u32,

	Affinity: usize,

	PriorityClass: u32,

	SchedulingClass: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct IOCounters {
	ReadOperationCount: u64,

	WriteOperationCount: u64,

	OtherOperationCount: u64,

	ReadTransferCount: u64,

	WriteTransferCount: u64,

	OtherTransferCount: u64,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct ExtendedLimitInformation {
	BasicLimitInformation: BasicLimitInformation,

	IOInfo: IOCounters,

	ProcessMemoryLimit: usize,

	JobMemoryLimit: usize,

	PeakProcessMemoryUsed: usize,

	PeakJobMemoryUsed: usize,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct CPURateControlInformation {
	ControlFlags: u32,

	CPURate: u32,
}

#[link(name = "kernel32")]
unsafe extern "system" {

	fn CreateJobObjectW(
		lpJobAttributes: *mut c_void,

		lpName: *const u16,
	) -> *mut c_void;

	fn SetInformationJobObject(
		hJob: *mut c_void,

		JobObjectInformationClass: u32,

		lpJobObjectInformation: *const c_void,

		cbJobObjectInformationLength: u32,
	) -> i32;

	fn AssignProcessToJobObject(
		hJob: *mut c_void,

		hProcess: *mut c_void,
	) -> i32;

	fn TerminateJobObject(hJob: *mut c_void, uExitCode: u32) -> i32;

	fn CloseHandle(hObject: *mut c_void) -> i32;

	fn GetLastError() -> u32;
}

/// Build the `AirError::Plugin` for a failed `kernel32` call.
fn LastError(Operation: &str) -> AirError {
	let Code = unsafe { GetLastError() };

	AirError::Plugin(format!(
		"Sandbox job object {} failed with Windows error {}",
		Operation, Code
	))
}

/// Owned Windows Job Object handle.
///
/// `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` is always configured, so closing the
/// handle (including in `Drop`) terminates every process still in the job.
pub struct PluginSandboxWindows {
	Handle: usize,
}

impl PluginSandboxWindows {
	/// Create a Job Object from `config`, apply its limits and assign the
	/// process behind `ProcessHandle` to it.
	///
	/// `ProcessHandle` is a raw Win32 process handle with `PROCESS_SET_QUOTA`
	/// and `PROCESS_TERMINATE` access, such as the handle returned by
	/// `Hosted::Process::Child::Raw_Handle`.
	///
	/// # Errors
	///
	/// Returns `AirError::Plugin` when the sandbox is disabled or any Job
	/// Object call fails; the job handle is closed before returning.
	pub fn Create(
		config: &PluginSandboxConfig,

		ProcessHandle: usize,
	) -> Result<Self> {
		let Limits = WindowsLimits::Fn(config).ok_or_else(|| {
			AirError::Plugin(
				"Sandbox is disabled; no job object created".to_string(),
			)
		})?;

		let Raw = unsafe {
			CreateJobObjectW(
				std::ptr::null_mut::<c_void>(),
				std::ptr::null::<u16>(),
			)
		};

		if Raw.is_null() {
			return Err(LastError("CreateJobObjectW"));
		}

		let Job = Self { Handle: Raw as usize };

		let Extended = ExtendedLimitInformation {
			BasicLimitInformation: BasicLimitInformation {
				LimitFlags: Limits.LimitFlags,

				..Default::default()
			},

			ProcessMemoryLimit: Limits.ProcessMemoryLimit,

			JobMemoryLimit: Limits.JobMemoryLimit,

			..Default::default()
		};

		let Status = unsafe {
			SetInformationJobObject(
				Raw,
				{
					let Eliminated: u32 = 9;

					Eliminated
				},
				(&Extended as *const ExtendedLimitInformation).cast::<c_void>(),
				std::mem::size_of::<ExtendedLimitInformation>() as u32,
			)
		};

		if Status == 0 {
			return Err(LastError("SetInformationJobObject(extended limits)"));
		}

		if let Some(CPURate) = Limits.CPURate {
			let CPU = CPURateControlInformation {
				ControlFlags: {
					let Eliminated: u32 = 0x1;

					Eliminated
				} | {
					let Eliminated: u32 = 0x4;

					Eliminated
				},

				CPURate,
			};

			let Status = unsafe {
				SetInformationJobObject(
					Raw,
					{
						let Eliminated: u32 = 15;

						Eliminated
					},
					(&CPU as *const CPURateControlInformation).cast::<c_void>(),
					std::mem::size_of::<CPURateControlInformation>() as u32,
				)
			};

			if Status == 0 {
				return Err(LastError(
					"SetInformationJobObject(cpu rate control)",
				));
			}
		}

		let Status = unsafe {
			AssignProcessToJobObject(Raw, ProcessHandle as *mut c_void)
		};

		if Status == 0 {
			return Err(LastError("AssignProcessToJobObject"));
		}

		Ok(Job)
	}

	/// Terminate every process in the job with exit code `1`.
	///
	/// # Errors
	///
	/// Returns `AirError::Plugin` when `TerminateJobObject` fails.
	pub fn Terminate(&self) -> Result<()> {
		let Status =
			unsafe { TerminateJobObject(self.Handle as *mut c_void, 1) };

		if Status == 0 {
			return Err(LastError("TerminateJobObject"));
		}

		Ok(())
	}
}

impl Drop for PluginSandboxWindows {
	fn drop(&mut self) {
		if self.Handle != 0 {
			unsafe {
				CloseHandle(self.Handle as *mut c_void);
			}
		}
	}
}
