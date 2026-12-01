# IANA timezones: DST policy

`dtt` resolves IANA zone names (`Europe/London`, `America/New_York`)
when built with the `iana-tz` feature:

```toml
[dependencies]
dtt = { version = "0.0.15", features = ["iana-tz"] }
```

The feature is off by default. Without it no zone data is compiled in
and no extra crate is in the dependency graph.

## API

| Method | Meaning |
|--------|---------|
| `DateTime::new_with_tz_iana(name)` | The current instant in `name`, with the offset in force now. |
| `DateTime::convert_to_iana(&self, name)` | The same instant in `name`, with the offset in force at that instant. |

Both return `Err(DateTimeError::InvalidTimezone)` for a name that is not
in the embedded database. Names are matched case-insensitively. The
short codes of `new_with_tz` / `convert_to_tz` (`EST_USA`, `IST_INDIA`)
are a separate fixed-offset API and keep resolving exactly as before;
they never go through the IANA tables.

## Where the data comes from

The zone data is the IANA tz database compiled into the
[`tzdb_data`](https://crates.io/crates/tzdb_data) crate as static
[`tz-rs`](https://crates.io/crates/tz-rs) values (tzdb `2026f` in
`tzdb_data` 0.2.6). Nothing is read from `/usr/share/zoneinfo` at run
time, so results are the same on every platform. Updating the data
means updating `tzdb_data`.

Past the last explicit transition in the data, the zone's POSIX TZ rule
(the TZif footer) applies, so far-future dates still follow the
current DST rules.

## Disambiguation

Both methods start from an **absolute instant** (a UTC time, or a local
time together with its offset). An instant has exactly one offset in a
zone, so there is never a choice to make:

- **Fall back** (Europe/London, 2024-10-27: at 01:00 UTC clocks go back
  from 02:00 BST to 01:00 GMT). The local times 01:00 to 01:59 occur
  twice. `00:30Z` becomes `01:30+01:00` (the first one, still BST) and
  `01:30Z` becomes `01:30+00:00` (the second one, GMT).
- **Spring forward** (Europe/London, 2024-03-31: at 01:00 UTC clocks go
  from 01:00 GMT to 02:00 BST). Local times 01:00 to 01:59 do not
  exist and are never produced: `00:59:59Z` is `00:59:59+00:00` and
  `01:30Z` is `02:30+01:00`.
- **At the transition instant itself**, the post-transition offset
  applies: `2024-10-27T01:00:00Z` is `01:00+00:00`.

`dtt` does not yet offer the reverse operation, building an instant
from a local wall-clock time in an IANA zone. That is where a gap or an
overlap would need a policy (earlier, later or error); it will be
specified here when it is added.

The tests that pin each rule are in `tests/test_iana.rs`.
