# UPLinkMCP — build and verification entry points

.PHONY: help all check lock build test lint fmt fmt-check hooks purity specs pages clean

help:
	@echo "make check        lock + fmt-check + build + test + lint + domain purity + specs"
	@echo "make lock         verify Cargo.lock matches workspace manifests"
	@echo "make build        build the Rust workspace"
	@echo "make test         run Rust tests"
	@echo "make lint         clippy, warnings denied"
	@echo "make fmt          rustfmt"
	@echo "make fmt-check    fail if rustfmt would change anything"
	@echo "make hooks        install git hooks (pre-commit rustfmt on staged .rs files)"
	@echo "make purity       assert the domain layer has no I/O, HTTP, or MCP SDK deps"
	@echo "make specs        specs/ is flat, every leaf has front matter and is in specs/AGENTS.md"
	@echo "make pages        assemble static GitHub Pages site in dist/pages/"
	@echo "make clean        remove build artifacts"

all: check

# .github/workflows/ci.yml runs the same checks; keep the two in step.
check: lock fmt-check build test lint purity specs

lock:
	./scripts/check-cargo-lock.sh

build:
	cargo build --locked --workspace

test:
	cargo test --locked --workspace

lint:
	cargo clippy --locked --workspace --all-targets -- -D warnings

fmt:
	cargo fmt --all

fmt-check:
	cargo fmt --all --check

hooks:
	git config core.hooksPath .githooks
	@echo "git hooks installed from .githooks/"

purity:
	./scripts/check-domain-purity.sh

specs:
	./scripts/check-specs.sh

pages:
	./scripts/build-pages.sh

clean:
	cargo clean
	rm -rf dist
