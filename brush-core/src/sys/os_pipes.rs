//! Anonymous pipes backed by the operating system.

pub(crate) use std::io::{PipeReader, PipeWriter, pipe};

/// Whether a command the shell starts can open a pipe the shell holds by its
/// `/dev/fd/N` path, as a process substitution given as an argument needs.
pub(crate) const PIPES_HAVE_FD_PATHS: bool = true;
