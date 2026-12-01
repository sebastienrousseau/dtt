#![allow(missing_docs)]
// Copyright © 2025 DateTime (DTT) library. All rights reserved.
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Proves `format_rfc3339_into` does not allocate (#137).
//!
//! The global allocator counts every allocation in this test binary.
//! It runs without the libtest harness (`harness = false` in
//! `Cargo.toml`), so `main` is the only thread and nothing else can
//! allocate while the measured region is open.

use dtt::DateTime;
use stats_alloc::{Region, StatsAlloc, INSTRUMENTED_SYSTEM};
use std::alloc::System;
use std::fmt::Write;
use time::{Duration, UtcOffset};

#[global_allocator]
static GLOBAL: &StatsAlloc<System> = &INSTRUMENTED_SYSTEM;

fn main() {
    let offset = UtcOffset::from_hms(-5, -30, 0).unwrap();
    let value =
        (DateTime::from_components(2024, 1, 15, 10, 30, 0, offset)
            .unwrap()
            + Duration::nanoseconds(123_456_789))
        .unwrap();
    let mut buf = String::with_capacity(64 * 1024);

    // Control: the allocating API is seen by the counter.
    let control = Region::new(GLOBAL);
    let owned = value.format_rfc3339().unwrap();
    assert!(control.change().allocations >= 1);

    let region = Region::new(GLOBAL);
    for _ in 0..1000 {
        value.format_rfc3339_into(&mut buf).unwrap();
        buf.write_char('\n').unwrap();
    }
    let stats = region.change();
    assert_eq!(stats.allocations, 0, "{stats:?}");
    assert_eq!(stats.reallocations, 0, "{stats:?}");
    assert_eq!(buf.lines().next(), Some(owned.as_str()));
    println!("format_rfc3339_into: 1000 calls, 0 allocations: ok");
}
