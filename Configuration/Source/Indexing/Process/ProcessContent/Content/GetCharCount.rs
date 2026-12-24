use std::path::PathBuf;
use crate::Result;

/// Count Unicode scalar values in `content`.
pub fn Fn(content:&str) -> usize { content.chars().count() }
