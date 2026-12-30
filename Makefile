# Day-to-day targets. CI runs `make check`, `make test`, `make features`,
# `make doc`, and the adapters' `make misty`, `make tuity`, `make facade`, and
# `make gui-check` on every pull request and when started by hand; `make ci`
# runs them all locally.
.PHONY: build test lint fmt check features doc ci gui gui-check misty misty-published tuity facade publish-checks pre-publish publish clean

# Each feature a host may turn on alone; `make test` covers them together.
FEATURES := serde syntax-engine syntax-json syntax-markdown syntax-python syntax-rust syntax-textmate syntax-toml

# The workspace version, which every published crate shares and `make
# publish` publishes and tags.
VERSION := $(shell sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)

build:
	cargo build -p cherry-engine

test:
	cargo test -p cherry-engine --all-features

lint:
	cargo clippy -p cherry-engine --all-targets --all-features -- -D warnings

fmt:
	cargo fmt --all

check:
	cargo fmt --all --check
	$(MAKE) lint

# Lints and tests the crate with no features, then with each feature alone.
# The random-key fuzz tests, most of the suite's run time, are skipped here:
# `make test` runs them once with every feature on, which covers the most code.
FEATURE_TEST_ARGS := -- --skip random_keys

features:
	cargo clippy -p cherry-engine --all-targets --no-default-features -- -D warnings
	cargo test -p cherry-engine --no-default-features $(FEATURE_TEST_ARGS)
	for feature in $(FEATURES); do \
		cargo clippy -p cherry-engine --all-targets --no-default-features --features $$feature -- -D warnings \
			&& cargo test -p cherry-engine --no-default-features --features $$feature $(FEATURE_TEST_ARGS) \
			|| exit 1; \
	done

# The GUI example, a crate of its own on egui: `make gui FILE=crates/cherry-engine/src/lib.rs`.
gui:
	cargo run -p cherry-egui -- $(FILE)

gui-check:
	cargo clippy -p cherry-egui -- -D warnings

# Cherry on misty, a crate of its own (`cherry-misty`): linted, tested,
# and formatted apart, so the engine's targets never compile misty.
misty:
	cargo fmt -p cherry-misty --check
	cargo clippy -p cherry-misty --all-targets --all-features -- -D warnings
	cargo test -p cherry-misty --all-features

# `make misty` on the misty crates.io has, which users get, whatever
# `.cargo/config.toml` patches it with here: run on a copy of the tree (what
# git tracks or would, on the committed lock file) outside this directory,
# where cargo does not read that file. The copy goes when it is done.
misty-published:
	@tree="$$(mktemp -d)" && trap 'rm -rf "$$tree"' EXIT && set -e; \
	export GIT_INDEX_FILE="$$tree/index"; \
	git read-tree HEAD; \
	git add --all -- . ':!Cargo.lock'; \
	git checkout-index --all --prefix="$$tree/cherry/"; \
	unset GIT_INDEX_FILE; \
	CARGO_TARGET_DIR="$(CURDIR)/target/misty-published" $(MAKE) -C "$$tree/cherry" misty

# Cherry on tuity, a crate of its own (`cherry-tuity`), as `misty` above.
tuity:
	cargo fmt -p cherry-tuity --check
	cargo clippy -p cherry-tuity --all-targets -- -D warnings
	cargo clippy -p cherry-tuity --all-targets --all-features -- -D warnings
	cargo test -p cherry-tuity --all-features
	RUSTDOCFLAGS="-D warnings" cargo doc -p cherry-tuity --no-deps --all-features

# The crate apps add (`cherry`), which only re-exports: built with no
# toolkit, as an app on another toolkit takes it, and with every feature,
# its docs too.
facade:
	cargo clippy -p cherry --no-default-features -- -D warnings
	cargo clippy -p cherry --all-features -- -D warnings
	RUSTDOCFLAGS="-D warnings" cargo doc -p cherry --no-deps --all-features

doc:
	RUSTDOCFLAGS="-D warnings" cargo doc -p cherry-engine --no-deps

# Everything CI checks, in one run: a pass here is a pass there.
ci: check test features doc misty tuity facade gui-check

# Where `pre-publish` records the commit it passed on. The tree must be clean
# to get there, so the commit names exactly what was checked.
PRE_PUBLISH_PASSED := target/pre-publish-passed

# What both `pre-publish` and `publish` check first: no uncommitted changes
# and a version not tagged yet.
publish-checks:
	@test -z "$$(git status --porcelain)" || { echo "Commit or stash your changes first."; exit 1; }
	@! git rev-parse -q --verify "refs/tags/v$(VERSION)" >/dev/null || { echo "Tag v$(VERSION) exists: bump the version first."; exit 1; }

# Everything short of publishing: the release checks, then every published
# crate packaged and built as crates.io would, without uploading.
pre-publish: publish-checks
	$(MAKE) ci misty-published
	cargo publish --workspace --dry-run
	git rev-parse HEAD > $(PRE_PUBLISH_PASSED)
	@echo "Dry run passed: Cherry $(VERSION) is ready to publish; nothing was uploaded."

# Publishes every published crate to crates.io, each after the ones it
# depends on, and tags the release, after the checks and a yes. The checks
# are skipped when `pre-publish` already passed on this commit. `cargo
# publish` packages and verifies each crate itself before uploading. A
# published version can be yanked but never deleted.
publish: publish-checks
	@if [ "$$(cat $(PRE_PUBLISH_PASSED) 2>/dev/null)" = "$$(git rev-parse HEAD)" ]; then \
		echo "pre-publish passed on this commit: skipping the checks."; \
	else \
		$(MAKE) ci misty-published; \
	fi
	@read -p "Publish cherry-engine, cherry-misty, cherry-tuity, and cherry $(VERSION) to crates.io? [y/N] " answer && [ "$$answer" = y ]
	cargo publish --workspace
	git tag -a "v$(VERSION)" -m "Cherry $(VERSION)"
	git push origin "v$(VERSION)"

clean:
	cargo clean
