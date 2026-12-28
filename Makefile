# Day-to-day targets. CI runs `make check`, `make test`, `make features`,
# `make doc`, and the adapters' `make misty`, `make tuity`, `make facade`, and
# `make gui-check` on every pull request and when started by hand; `make ci`
# runs them all locally.
.PHONY: build test lint fmt check features doc ci gui gui-check misty tuity facade publish-checks release-tree pre-publish publish clean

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

# Cherry on tuity, a crate of its own (`cherry-tuity`), as `misty` above.
tuity:
	cargo fmt -p cherry-tuity --check
	cargo clippy -p cherry-tuity --all-targets -- -D warnings
	cargo test -p cherry-tuity
	RUSTDOCFLAGS="-D warnings" cargo doc -p cherry-tuity --no-deps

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

# Where a release is checked and published from: a fresh clone of the commit,
# with a build directory kept between releases. It is outside this checkout so
# that a `.cargo/config.toml` here (a patch to a local misty, say), which cargo
# would also find from a directory inside, never reaches a release.
RELEASE_DIR := $(or $(XDG_CACHE_HOME),$(HOME)/.cache)/cherry-release
RELEASE_TREE := $(RELEASE_DIR)/tree
IN_RELEASE_TREE := cd "$(RELEASE_TREE)" && CARGO_TARGET_DIR="$(RELEASE_DIR)/target"

# Where `pre-publish` records the commit it passed on, which names exactly what
# was checked: the release tree holds nothing else.
PRE_PUBLISH_PASSED := target/pre-publish-passed

# What both `pre-publish` and `publish` check first: no uncommitted changes,
# which would be left out, and a version not tagged yet. `Cargo.lock` may differ,
# as a local patch makes it: the release uses the committed one.
publish-checks:
	@test -z "$$(git status --porcelain -- ':!Cargo.lock')" || { echo "Commit or stash your changes first."; exit 1; }
	@! git rev-parse -q --verify "refs/tags/v$(VERSION)" >/dev/null || { echo "Tag v$(VERSION) exists: bump the version first."; exit 1; }

release-tree: publish-checks
	rm -rf "$(RELEASE_TREE)"
	mkdir -p "$(RELEASE_DIR)"
	git clone --quiet --shared . "$(RELEASE_TREE)"

# Everything short of publishing: the release checks, then every published
# crate packaged and built as crates.io would, without uploading.
pre-publish: release-tree
	$(IN_RELEASE_TREE) $(MAKE) ci
	$(IN_RELEASE_TREE) cargo publish --workspace --locked --dry-run
	mkdir -p $(dir $(PRE_PUBLISH_PASSED))
	git -C "$(RELEASE_TREE)" rev-parse HEAD > $(PRE_PUBLISH_PASSED)
	@echo "Dry run passed: Cherry $(VERSION) is ready to publish; nothing was uploaded."

# Publishes every published crate to crates.io, each after the ones it
# depends on, and tags the release, after the checks and a yes. The checks
# are skipped when `pre-publish` already passed on this commit. `cargo
# publish` packages and verifies each crate itself before uploading. A
# published version can be yanked but never deleted.
publish: release-tree
	@if [ "$$(cat $(PRE_PUBLISH_PASSED) 2>/dev/null)" = "$$(git -C '$(RELEASE_TREE)' rev-parse HEAD)" ]; then \
		echo "pre-publish passed on this commit: skipping the checks."; \
	else \
		$(IN_RELEASE_TREE) $(MAKE) ci; \
	fi
	@read -p "Publish cherry-engine, cherry-misty, cherry-tuity, and cherry $(VERSION) to crates.io? [y/N] " answer && [ "$$answer" = y ]
	$(IN_RELEASE_TREE) cargo publish --workspace --locked
	git tag -a "v$(VERSION)" -m "Cherry $(VERSION)" "$$(git -C '$(RELEASE_TREE)' rev-parse HEAD)"
	git push origin "v$(VERSION)"

clean:
	cargo clean
