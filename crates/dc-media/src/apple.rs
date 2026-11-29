//! Shared ABI types for the native camera and screen capture bridges.
#![allow(unsafe_code)]

use std::ffi::{CStr, c_char, c_void};

pub(crate) type WantFrame = extern "C" fn(*mut c_void) -> bool;
pub(crate) type VideoFrame = extern "C" fn(*mut c_void, *const u8, usize, usize, usize, usize);
pub(crate) type ErrorBuffer = [c_char; 512];

pub(crate) fn error_text(error: &ErrorBuffer) -> String {
    // SAFETY: The caller zero-initializes the buffer. The bridge only writes with bounded snprintf.
    unsafe { CStr::from_ptr(error.as_ptr()) }
        .to_string_lossy()
        .into_owned()
}

/// Copies the live CoreVideo bytes, accounting for alignment padding at the end of each row.
pub(crate) unsafe fn pack_bgra(
    data: *const u8,
    len: usize,
    width: usize,
    height: usize,
    stride: usize,
) -> Option<Vec<u8>> {
    let row_bytes = width.checked_mul(4)?;
    if data.is_null() || width == 0 || height == 0 || len > isize::MAX as usize {
        return None;
    }
    // SAFETY: The bridge guarantees this range is readable for the duration of the synchronous callback.
    let bytes = unsafe { std::slice::from_raw_parts(data, len) };
    let mut packed = Vec::new();
    crate::picture::pack_plane(&mut packed, bytes, stride, row_bytes, height)?;
    Some(packed)
}
