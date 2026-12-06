#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0 OR MIT
#
# Prepare the docs site built by tools/docs-site.sh for Cloudflare
# Workers static assets (docs-site/wrangler.jsonc), as the shared
# pipelines docs.yml does for the other Rust crates:
#
#   _redirects  301 from / and /dtt to the crate page, and from each
#               directory URL to its index.html (rustdoc links files by
#               name, so wrangler.jsonc sets html_handling to none)
#   _headers    security headers; the CSP allows rustdoc's few inline
#               scripts and handlers by hash
#   404.html    a noindex page, served with status 404 for any missing
#               path (not_found_handling: 404-page)
#
# Usage: tools/workers-site.sh
# Environment:
#   DOCS_OUT  site directory (default target/doc)

set -euo pipefail

cd "$(dirname "$0")/.."

readonly CRATE="dtt"
readonly DOMAIN="docs.dttlib.com"
readonly OUT="${DOCS_OUT:-target/doc}"

fail() {
  echo "workers-site: $*" >&2
  exit 1
}

write_redirects() {
  {
    echo "# rustdoc links files by name; a directory URL goes to its index.html."
    echo "/ /${CRATE}/index.html 301"
    echo "/${CRATE} /${CRATE}/index.html 301"
    echo "/*/ /:splat/index.html 301"
  } >"$OUT/_redirects"
}

# sha256 of every inline script and inline event handler, as CSP sources.
inline_hashes() {
  python3 - "$OUT" <<'PY'
import base64, hashlib, pathlib, re, sys

script = re.compile(r"<script(?![^>]*\bsrc=)[^>]*>(.*?)</script>", re.S)
handler = re.compile(r'\son[a-z]+="([^"]*)"')
found = set()
for page in pathlib.Path(sys.argv[1]).rglob("*.html"):
    text = page.read_text(encoding="utf-8", errors="replace")
    found.update(script.findall(text))
    found.update(handler.findall(text))
digest = lambda s: base64.b64encode(hashlib.sha256(s.encode()).digest()).decode()
print(" ".join(sorted(f"'sha256-{digest(s)}'" for s in found if s.strip())))
PY
}

write_headers() {
  local hashes csp
  hashes=$(inline_hashes)
  [ -n "$hashes" ] || fail "found no inline scripts; has rustdoc's output changed?"
  # Style attributes are rustdoc's own (table alignment).
  csp="default-src 'self'; script-src 'self' 'unsafe-hashes' $hashes;"
  csp="$csp style-src 'self'; style-src-attr 'unsafe-inline';"
  csp="$csp img-src 'self' data: https:; font-src 'self'; connect-src 'self';"
  csp="$csp object-src 'none'; base-uri 'self'; form-action 'self';"
  csp="$csp frame-ancestors 'none'; upgrade-insecure-requests"
  cat >"$OUT/_headers" <<EOH
/*
  Content-Security-Policy: $csp
  Strict-Transport-Security: max-age=63072000; includeSubDomains; preload
  X-Content-Type-Options: nosniff
  Referrer-Policy: strict-origin-when-cross-origin
  Permissions-Policy: camera=(), geolocation=(), microphone=()

/static.files/*
  Cache-Control: public, max-age=31536000, immutable
EOH
  echo "workers-site: $(wc -w <<<"$hashes") inline script and handler hashes in the CSP"
}

write_404() {
  printf '%s\n' '<!DOCTYPE html>' '<html lang="en">' '<head>' \
    '<meta charset="utf-8">' \
    '<meta name="viewport" content="width=device-width, initial-scale=1">' \
    '<meta name="robots" content="noindex">' '<link rel="icon" href="data:,">' \
    "<title>Page not found | ${DOMAIN}</title>" '</head>' '<body>' \
    '<main>' '<h1>Page not found</h1>' \
    "<p>This page is not in the documentation. <a href=\"/${CRATE}/index.html\">Go to the start</a>.</p>" \
    '</main>' '</body>' '</html>' >"$OUT/404.html"
}

# Workers static assets: at most 100,000 files, 25 MiB each.
check_limits() {
  local files big
  files=$(find "$OUT" -type f | wc -l)
  big=$(find "$OUT" -type f -size +25M)
  if [ "$files" -gt 100000 ] || [ -n "$big" ]; then
    fail "the site exceeds the Workers static assets limits ($files files) $big"
  fi
  echo "workers-site: $files files"
}

main() {
  [ -f "$OUT/${CRATE}/index.html" ] || fail "$OUT/${CRATE}/index.html is missing; run tools/docs-site.sh first"
  rm -f "$OUT/CNAME" "$OUT/.nojekyll" "$OUT/.lock"
  write_redirects
  write_headers
  write_404
  check_limits
}

main "$@"
