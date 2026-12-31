//! The close-mic onset, as a C call the towel recorder's audio callback makes.
//!
//! [`trigger::detect_onset`] is the detector. Everything else the phone calls goes through
//! flutter_rust_bridge, which is asynchronous and answered on Dart's side. An `AVCapture` audio
//! callback cannot wait on that, and reimplementing the detector in Swift would be a second onset.
//! This file is the one function that callback calls. It decides nothing of its own.

use trigger::onset::TRIM_S;
use trigger::{detect_onset, Onset};

/// How many samples [`TRIM_S`] is at `rate`.
///
/// The live take keeps a ring of this many samples, and after a strike it records this many more.
/// At one second that is `rate` samples. The callback asks rather than multiplying by one.
#[no_mangle]
pub extern "C" fn golf_trim_samples(rate: u32) -> u64 {
    (f64::from(rate) * TRIM_S).round() as u64
}

/// The close-mic reading of one mono buffer, written through the four out pointers.
///
/// `kind` is 0 for quiet, 1 for one strike, 2 for unclear. The sample and the trim are indices
/// into the buffer that was passed, and they are 0 unless `kind` is 1. The result is written
/// through pointers rather than returned: a returned struct is not a C type Swift will call.
///
/// # Safety
///
/// `samples` points at `len` mono `i16` values, or is null when `len` is 0. A null with a
/// non-zero `len` is undefined. Each out pointer is non-null and points at one value.
#[no_mangle]
pub unsafe extern "C" fn golf_detect_onset(
    samples: *const i16,
    len: usize,
    rate: u32,
    out_kind: *mut i64,
    out_sample: *mut u64,
    out_trim_start: *mut u64,
    out_trim_end: *mut u64,
) {
    let slice = if samples.is_null() || len == 0 {
        &[]
    } else {
        std::slice::from_raw_parts(samples, len)
    };
    let (kind, sample, trim_start, trim_end) = match detect_onset(slice, rate) {
        Onset::Quiet => (0, 0, 0, 0),
        Onset::Strike { sample, trim } => (1, sample as u64, trim.start as u64, trim.end as u64),
        Onset::Unclear => (2, 0, 0, 0),
    };
    *out_kind = kind;
    *out_sample = sample;
    *out_trim_start = trim_start;
    *out_trim_end = trim_end;
}
