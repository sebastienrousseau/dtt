#!/usr/bin/env bash
set -euo pipefail

# Performance budget check for DTT (#136).
#
# Runs the criterion benches for RFC 3339 parsing and formatting and
# fails when the mean time of `parse (RFC 3339)` exceeds the budget
# (default 200 ns, override with the first argument). The formatting
# means are printed for reference only.
#
# Usage: tools/bench_regression.sh [budget_ns]

budget_ns="${1:-200}"
cd "$(dirname "$0")/.."

cargo bench --bench benchmark -- --noplot \
  '^(parse \(RFC 3339\)|format_rfc3339|format_rfc3339_into)$'

mean_ns() {
  jq -r '.mean.point_estimate' "target/criterion/$1/new/estimates.json"
}

printf '%s\n' "machine: $(uname -sm)" "rustc: $(rustc --version)"
for bench in 'parse (RFC 3339)' 'format_rfc3339' 'format_rfc3339_into'; do
  printf '%-22s mean %8.2f ns\n' "${bench}" "$(mean_ns "${bench}")"
done

parse_ns="$(mean_ns 'parse (RFC 3339)')"
if awk -v m="${parse_ns}" -v b="${budget_ns}" 'BEGIN { exit !(m > b) }'; then
  printf 'FAIL: parse (RFC 3339) mean %.2f ns exceeds %s ns\n' \
    "${parse_ns}" "${budget_ns}" >&2
  exit 1
fi
printf 'OK: parse (RFC 3339) mean %.2f ns is within %s ns\n' \
  "${parse_ns}" "${budget_ns}"
