//! # LibraryAir::Indexing::State::CreateState::Validate::GetPermissionsString: return the nine owner/group/other `rwx` permission characters for the file on Unix

/// Return the nine owner/group/other `rwx` permission characters for the
/// file on Unix.
#[cfg(unix)]
pub fn Fn(metadata: &std::fs::Metadata) -> String {
	let mode = metadata.permissions().mode();

	let mut perms = String::new();

	// Read permission
	perms.push(if mode & 0o400 != 0 { 'r' } else { '-' });

	// Write permission
	perms.push(if mode & 0o200 != 0 { 'w' } else { '-' });

	// Execute permission
	perms.push(if mode & 0o100 != 0 { 'x' } else { '-' });

	// Group permissions
	perms.push(if mode & 0o040 != 0 { 'r' } else { '-' });

	perms.push(if mode & 0o020 != 0 { 'w' } else { '-' });

	perms.push(if mode & 0o010 != 0 { 'x' } else { '-' });

	// Other permissions
	perms.push(if mode & 0o004 != 0 { 'r' } else { '-' });

	perms.push(if mode & 0o002 != 0 { 'w' } else { '-' });

	perms.push(if mode & 0o001 != 0 { 'x' } else { '-' });

	perms
}

/// Return `--------` on non-Unix systems.
#[cfg(not(unix))]
pub fn Fn(_metadata: &std::fs::Metadata) -> String { "--------".to_string() }

#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
