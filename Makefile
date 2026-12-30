# DTT — cross-platform task runner.
#
# Works identically on macOS, Linux, and WSL with any POSIX-compliant `make`.
# Run `make help` for the command list.

.PHONY: gates help all build test lint fmt fmt-check doc bench bench-check example verify coverage audit docs-site sbom clean install-hooks check-deps

help:
	@echo "DTT — common tasks (works on macOS, Linux, WSL)"
	@echo ""
	@echo "  make build         Build the library"
	@echo "  make test          Run all tests"
	@echo "  make lint          cargo clippy --all-targets -- -D warnings"
	@echo "  make fmt           cargo fmt"
	@echo "  make fmt-check     cargo fmt --check"
	@echo "  make doc           cargo doc --no-deps --open"
	@echo "  make docs-site     Build docs.dttlib.com (robots, sitemap, canonical)"
	@echo "  make bench         cargo bench"
	@echo "  make bench-check   Fail if parse (RFC 3339) exceeds 200 ns"
	@echo "  make example       cargo run --example dtt"
	@echo "  make verify        fmt-check + lint + test + gates (PR-ready gate)"
	@echo "  make gates         Complexity, dependencies, README, Markdown"
	@echo "  make coverage      Run cargo llvm-cov and print summary"
	@echo "  make audit         Run cargo-audit against RustSec database"
	@echo "  make sbom          Generate CycloneDX SBOM at dtt-sbom.cdx.json"
	@echo "  make check-deps    Run tools/check_dependencies.sh"
	@echo "  make install-hooks Install signed-commit pre-commit hook"
	@echo "  make clean         cargo clean"

all: verify

build:
	cargo build --all-targets

test:
	cargo test --all-targets

lint:
	cargo clippy --all-targets -- -D warnings

fmt:
	cargo fmt --all

fmt-check:
	cargo fmt --all -- --check

doc:
	cargo doc --no-deps --open

docs-site:
	./tools/docs-site.sh

bench:
	cargo bench

bench-check:
	./tools/bench_regression.sh 200

example:
	cargo run --example dtt

# Complexity ceilings, dependency baseline, README shape and Markdown.
# Needs python3, npx and rust-code-analysis-cli 0.0.25.
gates:
	python3 scripts/complexity-gate.py
	python3 scripts/dependency-gate.py
	python3 scripts/check-readme.py
	npx --yes markdownlint-cli2@0.18.1

verify: fmt-check lint test gates
	@echo ""
	@echo "✅ Ready to commit. Don't forget: git commit -S"

coverage:
	@command -v cargo-llvm-cov >/dev/null 2>&1 || { \
	    echo "Installing cargo-llvm-cov…"; \
	    cargo install cargo-llvm-cov; \
	}
	cargo llvm-cov --summary-only

audit:
	@command -v cargo-audit >/dev/null 2>&1 || { \
	    echo "Installing cargo-audit…"; \
	    cargo install cargo-audit; \
	}
	cargo-audit audit --deny warnings

sbom:
	@command -v cargo-cyclonedx >/dev/null 2>&1 || { \
	    echo "Installing cargo-cyclonedx…"; \
	    cargo install cargo-cyclonedx; \
	}
	cargo cyclonedx --format json --override-filename dtt-sbom
	@mv -f dtt-sbom.json dtt-sbom.cdx.json
	@echo "✅ SBOM written to dtt-sbom.cdx.json"

check-deps:
	./tools/check_dependencies.sh

install-hooks:
	./tools/install-hooks.sh

clean:
	cargo clean
