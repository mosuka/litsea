LITSEA_VERSION ?= $(shell cargo metadata --no-deps --format-version=1 | jq -r '.packages[] | select(.name=="litsea") | .version')
LITSEA_BINDING_CORE_VERSION ?= $(shell cargo metadata --no-deps --format-version=1 | jq -r '.packages[] | select(.name=="litsea-binding-core") | .version')
LITSEA_CLI_VERSION ?= $(shell cargo metadata --no-deps --format-version=1 | jq -r '.packages[] | select(.name=="litsea-cli") | .version')

# Python tooling for the litsea-python binding, kept in a venv inside the
# crate so it never touches the user's interpreter.
PYTHON_VENV_DIR := litsea-python/.venv
PYTHON          := $(PYTHON_VENV_DIR)/bin/python
PIP             := $(PYTHON_VENV_DIR)/bin/pip
MATURIN         := $(PYTHON_VENV_DIR)/bin/maturin
PYTEST          := $(PYTHON_VENV_DIR)/bin/pytest

# `litsea-ruby` links against libruby, and rb-sys reads the interpreter's
# configuration from RBCONFIG_* environment variables.
CARGO_WITH_RBCONFIG = ruby -rrbconfig -e 'RbConfig::CONFIG.each { |k, v| ENV["RBCONFIG_\#{k.upcase}"] = v }; exec(*ARGV)' --

# The versions of cbindgen, which makes the header of litsea-c
# (litsea-c/include/litsea.h) from its sources, and of cargo-c, which builds
# and installs the library. Both are pinned because another version can write
# the header or the pkg-config file differently, which check-header-litsea-c
# would report as a stale file. .github/actions/setup-litsea-c-tools reads
# them from here.
CBINDGEN_VERSION = 0.29.4
CARGO_C_VERSION = 0.10.28

# The version of cargo-ndk, which builds the crate litsea-java for the ABIs of
# Android (litsea-android/build.gradle.kts calls it).
# .github/actions/setup-litsea-android reads it from here.
CARGO_NDK_VERSION = 4.1.2

# Runs the C tests a second time with AddressSanitizer and
# UndefinedBehaviorSanitizer (scripts/test_litsea_c.sh). On Linux only: the
# leak check of AddressSanitizer is not in Apple's Clang.
LITSEA_C_SANITIZE ?= $(if $(filter Linux,$(shell uname -s)),1,0)

# Publishes the crate $(1) at the version $(2), unless crates.io has that
# version already. crates.io is asked in the recipe, not in an `ifeq`: make
# evaluates an `ifeq` whenever it reads this file, so every target would send
# the requests. The User-Agent names the caller, as crates.io asks, and
# nothing about the user or the machine.
define publish_crate
	@if curl -s -A litsea-makefile https://crates.io/api/v1/crates/$(1) \
		| jq -r 'select(.versions != null) | .versions[].num' 2>/dev/null \
		| grep -Fx "$(2)" >/dev/null; then \
		echo "$(1) $(2) is on crates.io already"; \
	else \
		(cd $(1) && cargo package && cargo publish) && sleep 10; \
	fi
endef

.DEFAULT_GOAL := help

help: ## Show help
	@echo "Available targets:"
	@grep -E '^[a-zA-Z0-9_-]+:.*?## .*$$' $(MAKEFILE_LIST) | awk 'BEGIN {FS = ":.*?## "}; {printf "  %-24s %s\n", $$1, $$2}'

clean: clean-litsea-android clean-litsea-c clean-litsea-dotnet clean-litsea-java clean-litsea-python clean-litsea-nodejs clean-litsea-php clean-litsea-ruby clean-litsea-wasm ## Clean the project
	cargo clean

clean-litsea-android: ## Clean litsea-android build artifacts (the Gradle builds; the native libraries are in target/)
	rm -rf litsea-android/build litsea-android/example/build litsea-android/example-test/build litsea-android/.gradle litsea-android/.kotlin target/android-packages

clean-litsea-c: ## Clean litsea-c, litsea-go and litsea-dotnet build artifacts in target/capi (the installed libraries, the C, the Go and the .NET tests)
	rm -rf target/capi

clean-litsea-dotnet: ## Clean litsea-dotnet build artifacts (the builds in target/dotnet)
	rm -rf target/dotnet

clean-litsea-java: ## Clean litsea-java build artifacts (the Maven build and the check of the package)
	rm -rf litsea-java/target target/java-package-check

clean-litsea-python: ## Clean litsea-python build artifacts
	rm -rf $(PYTHON_VENV_DIR)
	rm -rf litsea-python/dist
	rm -rf litsea-python/.pytest_cache
	rm -rf litsea-python/python/litsea/__pycache__
	rm -rf litsea-python/tests/__pycache__

format: ## Format the project
	cargo fmt

lint: ## Lint the project
	cargo clippy --workspace --all-targets -- -D warnings

check-docs: ## Build the API docs with rustdoc warnings as errors, as CI does
	RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps

test: ## Test the project (Rust workspace only; see test-litsea-python)
	cargo test --workspace

setup-litsea-c-tools: ## Install cbindgen and cargo-c at the pinned versions
	cbindgen --version 2>/dev/null | grep -qx 'cbindgen $(CBINDGEN_VERSION)' || cargo install --locked cbindgen --version $(CBINDGEN_VERSION)
	cargo cinstall --version 2>/dev/null | grep -q '^cargo-c $(CARGO_C_VERSION)+' || cargo install --locked cargo-c --version $(CARGO_C_VERSION)

check-cbindgen-version:
	@cbindgen --version 2>/dev/null | grep -qx 'cbindgen $(CBINDGEN_VERSION)' || { \
		echo "error: cbindgen $(CBINDGEN_VERSION) is needed (make setup-litsea-c-tools); found: $$(cbindgen --version 2>&1)" >&2; \
		exit 1; \
	}

header-litsea-c: check-cbindgen-version ## Make litsea-c/include/litsea.h from the sources (cbindgen)
	cbindgen --quiet --config litsea-c/cbindgen.toml --crate litsea-c --output litsea-c/include/litsea.h litsea-c

check-header-litsea-c: check-cbindgen-version ## Check that litsea-c/include/litsea.h is up to date, as CI does
	cbindgen --quiet --verify --config litsea-c/cbindgen.toml --crate litsea-c --output litsea-c/include/litsea.h litsea-c

# `test-hooks` adds the function that panics on purpose, which both the Rust
# and the C tests call. Without `remote_model`, only the unit tests run: the C
# tests ask for a download to fail.
test-litsea-c: ## Test litsea-c (Rust unit tests + C tests against the installed library; needs cargo-c and CMake)
	cargo test -p litsea-c --features test-hooks
	cargo test -p litsea-c --no-default-features --lib
	LITSEA_C_SANITIZE=$(LITSEA_C_SANITIZE) scripts/test_litsea_c.sh

lint-litsea-c: ## Lint litsea-c (clippy)
	cargo clippy -p litsea-c --features test-hooks --all-targets -- -D warnings
	cargo clippy -p litsea-c --no-default-features --all-targets -- -D warnings

build-litsea-c: ## Build litsea-c (cargo-c, release): the libraries, the header and the pkg-config file
	cargo cbuild --locked --release -p litsea-c --target-dir target/capi

test-litsea-go: ## Test litsea-go (go vet + go test against the installed library of litsea-c; needs cargo-c and Go)
	scripts/test_litsea_go.sh

# `go vet` needs the library of litsea-c, so it runs with the tests.
lint-litsea-go: ## Lint litsea-go (gofmt)
	@unformatted="$$(gofmt -l litsea-go)"; \
	if [ -n "$$unformatted" ]; then \
		echo "error: gofmt would change these files (make format-litsea-go):" >&2; \
		echo "$$unformatted" >&2; \
		exit 1; \
	fi

format-litsea-go: ## Format litsea-go (gofmt)
	gofmt -w litsea-go

test-litsea-dotnet: ## Test litsea-dotnet (the build, the tests and the package, against the installed library of litsea-c; needs cargo-c and the .NET SDK 10 or later)
	scripts/test_litsea_dotnet.sh

# The format and the style of litsea-dotnet. The analyzers (with the warnings
# as errors) run in the build of the tests (test-litsea-dotnet).
lint-litsea-dotnet: ## Lint litsea-dotnet (dotnet format --verify-no-changes)
	DOTNET_CLI_TELEMETRY_OPTOUT=1 dotnet format litsea-dotnet/Litsea.slnx --verify-no-changes

format-litsea-dotnet: ## Format litsea-dotnet (dotnet format)
	DOTNET_CLI_TELEMETRY_OPTOUT=1 dotnet format litsea-dotnet/Litsea.slnx

test-litsea-java: ## Test litsea-java (Rust unit tests, the Java tests under -Xcheck:jni and the package; needs Java 21 or later)
	scripts/test_litsea_java.sh

# The Maven Wrapper fetches Maven once, without retrying: fetch_maven.sh
# fetches it first, with a few attempts.
lint-litsea-java: ## Lint litsea-java (clippy + Spotless with google-java-format)
	cargo clippy -p litsea-java --features test-hooks --all-targets -- -D warnings
	scripts/fetch_maven.sh
	cd litsea-java && ./mvnw -B -ntp -q spotless:check

format-litsea-java: ## Format litsea-java (Spotless with google-java-format)
	scripts/fetch_maven.sh
	cd litsea-java && ./mvnw -B -ntp -q spotless:apply

check-docs-litsea-java: ## Build the Javadoc of litsea-java with its warnings as errors, as CI does
	scripts/fetch_maven.sh
	cd litsea-java && ./mvnw -B -ntp -q javadoc:javadoc

# The targets of litsea-android need the Android SDK (ANDROID_HOME), and those
# that build the library cargo-ndk and the Rust targets of the ABIs.
test-litsea-android: ## Test litsea-android (on the connected devices and emulators, and the AAR; needs the Android SDK)
	scripts/test_litsea_android.sh

lint-litsea-android: ## Lint litsea-android (Android lint + Spotless with google-java-format and ktfmt)
	litsea-android/gradlew -p litsea-android --console=plain spotlessCheck lintRelease :example:lintRelease

format-litsea-android: ## Format litsea-android (Spotless with google-java-format and ktfmt)
	litsea-android/gradlew -p litsea-android --console=plain spotlessApply

check-docs-litsea-android: ## Build the Javadoc of litsea-android with its warnings as errors, as CI does
	litsea-android/gradlew -p litsea-android --console=plain javadoc

$(PYTHON_VENV_DIR):
	python3 -m venv $(PYTHON_VENV_DIR)
	$(PIP) install --quiet --upgrade pip

setup-venv: $(PYTHON_VENV_DIR) ## Create the litsea-python venv and install dev tools
	$(PIP) install --quiet maturin pytest mypy ruff

test-litsea-python: setup-venv ## Test litsea-python (Rust unit tests + pytest)
	cargo test -p litsea-python --lib
	cd litsea-python && VIRTUAL_ENV=$(abspath $(PYTHON_VENV_DIR)) $(abspath $(MATURIN)) develop --quiet && $(abspath $(PYTEST)) tests/ -v

clean-litsea-nodejs: ## Clean litsea-nodejs build artifacts
	rm -rf litsea-nodejs/node_modules
	rm -rf litsea-nodejs/npm
	rm -f litsea-nodejs/*.node
	rm -f litsea-nodejs/package-lock.json

test-litsea-nodejs: ## Test litsea-nodejs (Rust unit tests + node --test + tsc on index.d.ts)
	cargo test -p litsea-nodejs --lib
	cd litsea-nodejs && npm install --silent --no-audit --no-fund && npx napi build --platform -p litsea-nodejs && npm test && npm run typecheck

lint-litsea-nodejs: ## Lint litsea-nodejs (clippy)
	cargo clippy -p litsea-nodejs --all-targets -- -D warnings

# Files that phpize / configure / make leave inside litsea-php/ (the build path
# PIE uses). Listed by name because `phpize --clean` also deletes tests/*.php,
# which would remove the PHPUnit suite. Keep in sync with the litsea-php block
# in .gitignore.
PHPIZE_ARTIFACTS = build modules autom4te.cache .libs configure configure.ac \
	config.h config.h.in config.h.in~ config.log config.nice config.status \
	config.cache Makefile Makefile.fragments Makefile.objects libtool \
	run-tests.php tmp-php.ini

# composer.json lives at the repository root (Packagist reads it there), so
# Composer's output lands at the root too.
clean-litsea-php: ## Clean litsea-php build artifacts
	rm -rf vendor composer.lock .phpunit.cache .tmp/pie-stage
	cd litsea-php && rm -rf $(PHPIZE_ARTIFACTS) *.lo *.la

test-litsea-php: ## Test litsea-php (Rust unit tests + PHPUnit)
	cargo test -p litsea-php --lib
	cargo build -p litsea-php
	composer validate --strict --no-check-publish
	composer install --quiet --no-interaction
	LIB=$$(find target/debug -maxdepth 1 \( -name 'liblitsea_php.so' -o -name 'liblitsea_php.dylib' \) | head -1) && \
		php -d extension=$$LIB vendor/bin/phpunit -c litsea-php/phpunit.xml.dist

# Exercises the build path PIE uses (phpize / configure / make / make install)
# without touching the system: the module is staged under .tmp/ and loaded
# into a php that reads no ini files. After `make`, `make -q` must find
# modules/litsea.so up to date: its recipe is the only one that runs cargo, so
# `sudo make install` after `make` would not rebuild. Asking make, rather than
# grepping `make -n` for "cargo", keeps a checkout path that contains "cargo"
# from failing the check (#329).
test-litsea-php-pie: ## Test litsea-php through the phpize build that PIE runs
	cd litsea-php && rm -rf $(PHPIZE_ARTIFACTS) && \
		phpize && \
		./configure --with-php-config="$$(command -v php-config)" && \
		make && \
		php -n -d extension="$$PWD/modules/litsea.so" -m | grep -qx litsea && \
		make -q modules/litsea.so && \
		make install INSTALL_ROOT="$$PWD/../.tmp/pie-stage" && \
		test -f "$$PWD/../.tmp/pie-stage$$(php-config --extension-dir)/litsea.so" && \
		rm -rf "$$PWD/../.tmp/pie-stage" $(PHPIZE_ARTIFACTS)

# The stub file is generated from the compiled extension so it cannot drift
# from the Rust source; StubsTest fails when it is out of date.
stubs-litsea-php: ## Regenerate litsea-php/stubs/litsea.stubs.php from the built extension
	cargo build -p litsea-php
	LIB=$$(find target/debug -maxdepth 1 \( -name 'liblitsea_php.so' -o -name 'liblitsea_php.dylib' \) | head -1) && \
		php -n -d extension=$$LIB litsea-php/tools/generate-stubs.php > litsea-php/stubs/litsea.stubs.php

lint-litsea-php: ## Lint litsea-php (clippy)
	cargo clippy -p litsea-php --all-targets -- -D warnings

clean-litsea-ruby: ## Clean litsea-ruby build artifacts
	rm -rf litsea-ruby/tmp
	rm -rf litsea-ruby/pkg
	rm -f litsea-ruby/lib/litsea/litsea_ruby.so
	rm -f litsea-ruby/Gemfile.lock

# Fails early with an actionable message when the active Ruby has no
# bundler (rbenv's `system` Ruby often does not).
check-bundler:
	@bundle --version >/dev/null 2>&1 || { \
		echo "bundler is not usable with $$(ruby --version)."; \
		echo "A version manager's shim can exist while the selected Ruby has no bundler."; \
		echo "Select a Ruby that has it, e.g. 'rbenv local 3.4.9', or run 'gem install bundler'."; \
		exit 1; \
	}

test-litsea-ruby: check-bundler ## Test litsea-ruby (Rust unit tests + minitest)
	$(CARGO_WITH_RBCONFIG) cargo test -p litsea-ruby --lib
	cd litsea-ruby && bundle install --quiet && bundle exec rake compile && bundle exec rake test

# Installs the source gem with `gem install` in a clean Ruby container, as a
# user would, and segments with it (litsea-ruby/test/gem/). The litsea crates
# are compiled from this checkout rather than crates.io, so unreleased changes
# are tested too; release.yml runs the same script against crates.io.
RUBY_GEM_TEST_IMAGE ?= ruby:3.3

test-litsea-ruby-gem: package-litsea-ruby ## Test installing the litsea-ruby gem in a clean container (needs Docker)
	docker run --rm -v "$(CURDIR):/src:ro" -e LITSEA_SOURCE_DIR=/src $(RUBY_GEM_TEST_IMAGE) \
		bash /src/litsea-ruby/test/gem/install_and_test.sh --setup /src/litsea-ruby/pkg/litsea-$(LITSEA_VERSION).gem

lint-litsea-ruby: check-bundler ## Lint litsea-ruby (clippy + rubocop)
	$(CARGO_WITH_RBCONFIG) cargo clippy -p litsea-ruby --all-targets -- -D warnings
	cd litsea-ruby && bundle exec rubocop

clean-litsea-wasm: ## Clean litsea-wasm build artifacts
	rm -rf litsea-wasm/pkg

# Which browser drives the headless tests. Firefox by default; override with
# `make test-litsea-wasm WASM_BROWSER=chrome`.
WASM_BROWSER ?= firefox

test-litsea-wasm: ## Test litsea-wasm (Rust unit tests + headless browser tests)
	cargo test -p litsea-wasm --lib
	./litsea-wasm/tests/generate_fixtures.sh
	cd litsea-wasm && wasm-pack test --headless --$(WASM_BROWSER)

lint-litsea-wasm: ## Lint litsea-wasm (clippy on wasm32)
	cargo clippy -p litsea-wasm --target wasm32-unknown-unknown -- -D warnings

lint-litsea-python: setup-venv ## Lint litsea-python (clippy + ruff + mypy)
	cargo clippy -p litsea-python --all-targets -- -D warnings
	cd litsea-python && $(abspath $(PYTHON_VENV_DIR))/bin/ruff check python/ tests/ examples/
	cd litsea-python && $(abspath $(PYTHON_VENV_DIR))/bin/ruff format --check python/ tests/ examples/
	cd litsea-python && $(abspath $(PYTHON_VENV_DIR))/bin/mypy python/ tests/ examples/

build: ## Build the project
	cargo build --release

build-litsea-python: setup-venv ## Build a release wheel for litsea-python
	cd litsea-python && VIRTUAL_ENV=$(abspath $(PYTHON_VENV_DIR)) $(abspath $(MATURIN)) build --release --out dist

build-litsea-ruby: check-bundler ## Build litsea-ruby (release)
	cd litsea-ruby && bundle install --quiet && bundle exec rake compile -- --release

package-litsea-ruby: check-bundler ## Build the litsea-ruby source gem into litsea-ruby/pkg/
	cd litsea-ruby && bundle install --quiet && bundle exec rake build

# The release job publishes litsea-wasm/pkg/ as built here. wasm-pack writes a
# package.json whose `files` lists only the wasm module, its JS glue and its
# typings, so the cache helper copied next to them is added there too, or npm
# leaves it out of the package (#286).
build-litsea-wasm: ## Build litsea-wasm (wasm-pack, --target web) into litsea-wasm/pkg/
	cd litsea-wasm && wasm-pack build --release --target web --out-dir pkg
	cp litsea-wasm/js/cache.js litsea-wasm/js/cache.d.ts litsea-wasm/pkg/
	cd litsea-wasm/pkg && npm pkg set 'files[]=cache.js' 'files[]=cache.d.ts'

check-litsea-wasm-package: ## Check that the npm package in litsea-wasm/pkg/ ships the cache helper (after build-litsea-wasm)
	cd litsea-wasm/pkg && npm pack --dry-run --json | node ../tests/check_package.mjs

build-litsea-php: ## Build litsea-php (release)
	cargo build -p litsea-php --release

build-litsea-nodejs: ## Build litsea-nodejs (release)
	cd litsea-nodejs && npm install --silent --no-audit --no-fund && npx napi build --platform --release -p litsea-nodejs

check-wasm: ## Check the wasm32 build (litsea and the binding core)
	cargo check -p litsea --target wasm32-unknown-unknown --no-default-features
	cargo check -p litsea-binding-core --target wasm32-unknown-unknown --no-default-features

check-models: ## Train the bundled models again and check that they are the files in models/ (LANGUAGES="thai lao" for some of them; needs the network)
	scripts/train_models.sh $(LANGUAGES)

bench: ## Benchmark the project
	cargo bench --bench bench

tag: ## Make a new tag for the current version
	git tag v$(LITSEA_VERSION)
	git push origin v$(LITSEA_VERSION)

publish: ## Publish the crate to crates.io
	$(call publish_crate,litsea,$(LITSEA_VERSION))
	$(call publish_crate,litsea-binding-core,$(LITSEA_BINDING_CORE_VERSION))
	$(call publish_crate,litsea-cli,$(LITSEA_CLI_VERSION))
