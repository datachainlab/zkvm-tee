.DEFAULT_GOAL := lint
.PHONY: fmt fmt-check taplo taplo-check lockfile-check lint clippy risc0-prepare clippy-groth16 \
	test test-guests shared-test risc0-test sp1-test test-binaries risc0-test-binaries \
	sp1-test-binaries e2e qemu-tools qemu-image qemu-e2e nitro-e2e risc0-test-guests \
	sp1-test-guests enclave eif contracts lint-contracts test-contracts bind
# Keep formatter writes and manifest reads sequential, even with make -j.
.NOTPARALLEL:

CARGO ?= cargo
TAPLO ?= taplo
FORGE ?= forge
# For example, CARGO_FLAGS=--offline when dependencies are already cached.
CARGO_FLAGS ?=

ZKVMS := risc0 sp1
WORKSPACES := . $(foreach zkvm,$(ZKVMS),$(zkvm) $(zkvm)/enclave $(zkvm)/test-guests \
	$(zkvm)/test-guests/builder) contracts/integration cli tools/qemu
GUESTS := $(addprefix risc0/test-guests/,leaf compose bypass probe edge) \
	$(addprefix sp1/test-guests/,leaf bypass compose probe)
TOML_FILES = $(shell git ls-files '*.toml')
# The shared libraries' production features, which their entry packages enable in other workspaces.
TEST_FEATURES := zkvm-tee-worker/runtime zkvm-tee-kms/enclave zkvm-tee-nitro/nsm \
	zkvm-tee-exec-commons/elf zkvm-tee-exec-commons/validation
RISC0_TEST_FEATURES := zkvm-tee-risc0-exec/worker
# Every SP1 feature but the difftest's `groth16`, which needs Go and libclang (see clippy-groth16).
SP1_TEST_FEATURES := zkvm-tee-sp1/attest zkvm-tee-sp1-exec/engine zkvm-tee-sp1-exec/worker
BINDINGS := ZkvmTeeRegistry ZkvmTeeTrustedRegistrarRegistry ZkvmTeeNitroValidatorRegistry \
	Risc0ZkvmTeeVerifier RiscZeroMockVerifier Sp1ZkvmTeeVerifier MockSp1Verifier CertManager \
	NitroValidator P384Verifier
CLIPPY = $(CARGO) clippy --locked $(CARGO_FLAGS) $(1) --all-targets -- -D warnings

fmt: taplo
fmt-check: FMT_CHECK := -- --check
fmt fmt-check:
	@set -eu; for workspace in $(WORKSPACES); do \
		$(CARGO) fmt --manifest-path $$workspace/Cargo.toml --all $(FMT_CHECK); \
	done

taplo-check: TAPLO_CHECK := --check
taplo taplo-check:
	$(TAPLO) fmt $(TAPLO_CHECK) --config taplo.toml $(TOML_FILES)

# Fails if a patch, such as a Guest's precompile, does not apply: its lockfile records it as unused.
lockfile-check:
	@if grep -n '^\[\[patch\.unused\]\]' $(WORKSPACES:%=%/Cargo.lock); then exit 1; fi

lint: fmt-check taplo-check lockfile-check clippy

# The prover's Git LFS files, fetched into Cargo's checkout of the fork (`risc0/fetch-zkrs.py`): the
# RISC Zero workspace's difftest builds the prover, so its Clippy and tests need them.
risc0-prepare:
	CARGO=$(CARGO) python3 risc0/fetch-zkrs.py $(CARGO_FLAGS)

# Clippy checks each test Guest natively in a separate invocation to preserve its feature set;
# it does not build Guest ELFs. It skips two features: the RISC Zero difftest's `cuda` only selects
# RISC Zero's CUDA prover, with no code of its own, and the SP1 difftest's `groth16` needs Go 1.24
# or later and libclang (see clippy-groth16).
clippy: risc0-prepare
	$(call CLIPPY,--workspace --features "$(TEST_FEATURES)")
	$(call CLIPPY,-p zkvm-tee-types --no-default-features)
	$(call CLIPPY,--manifest-path risc0/Cargo.toml --workspace --features "$(RISC0_TEST_FEATURES)")
	$(call CLIPPY,--manifest-path sp1/Cargo.toml --workspace --features "$(SP1_TEST_FEATURES)")
	@set -eu; for features in "" engine worker; do \
		$(call CLIPPY,--manifest-path sp1/Cargo.toml -p zkvm-tee-sp1-exec --no-default-features \
			--features "$$features"); \
	done
	$(call CLIPPY,--manifest-path sp1/Cargo.toml -p zkvm-tee-sp1-core --no-default-features)
	@set -eu; for zkvm in $(ZKVMS); do \
		$(call CLIPPY,--manifest-path $$zkvm/Cargo.toml -p zkvm-tee-$$zkvm --no-default-features); \
		for package in nitro-enclave worker-bin; do \
			$(call CLIPPY,--manifest-path $$zkvm/enclave/Cargo.toml -p zkvm-tee-$$zkvm-$$package); \
		done; \
		$(call CLIPPY,--manifest-path $$zkvm/test-guests/builder/Cargo.toml --all-features); \
	done
	@set -eu; for crate in $(GUESTS) contracts/integration cli tools/qemu; do \
		$(call CLIPPY,--manifest-path $$crate/Cargo.toml); \
	done
	@set -eu; for features in "" ethereum serve; do \
		$(call CLIPPY,--manifest-path cli/Cargo.toml --no-default-features --features "$$features"); \
	done

clippy-groth16:
	$(call CLIPPY,--manifest-path sp1/Cargo.toml -p zkvm-tee-sp1-difftest --features groth16)

# Each zkVM's worker, where its tests look for it.
test-binaries: $(ZKVMS:%=%-test-binaries)

$(ZKVMS:%=%-test-binaries): %-test-binaries:
	$(CARGO) build --manifest-path $*/enclave/Cargo.toml --locked $(CARGO_FLAGS) \
		-p zkvm-tee-$*-worker-bin

# Tests marked `ignore` need the test Guest records: run `make test-guests` first. Each part also
# runs alone, as CI runs them in separate jobs. The crates' features only add items, so the
# combined features run every test; Clippy checks the narrower feature sets and the enclaves'
# production packages (`make lint`).
test: shared-test risc0-test sp1-test

# The shared libraries (the root workspace) and the QEMU tools, which depend on no zkVM.
shared-test:
	$(CARGO) test --workspace --locked $(CARGO_FLAGS) --features "$(TEST_FEATURES)"
	$(CARGO) test --manifest-path tools/qemu/Cargo.toml --locked $(CARGO_FLAGS)

risc0-test: risc0-test-binaries risc0-prepare
	$(CARGO) test --manifest-path risc0/Cargo.toml --workspace --locked $(CARGO_FLAGS) \
		--features "$(RISC0_TEST_FEATURES)" -- --include-ignored

# Not the SP1 difftest, which alone needs SP1's SDK and prover: Clippy checks it, and its unit
# tests run where it is built (docs/DEVELOPMENT.md, "Differential tests").
sp1-test: sp1-test-binaries
	$(CARGO) test --manifest-path sp1/Cargo.toml --workspace --exclude zkvm-tee-sp1-difftest \
		--locked $(CARGO_FLAGS) --features "$(SP1_TEST_FEATURES)" -- --include-ignored

# The command line end to end (cli/tests/e2e/qemu.rs): enclaves of both zkVMs' EIFs in QEMU, with
# a simulated NSM, `nitro serve` in front of them, and their verifiers on Anvil. It needs Docker,
# the test Guest records (`make test-guests`) and Foundry's anvil; `.NOTPARALLEL` keeps the builds
# before the run. The enclaves run in containers of the QEMU tools' image, or, with
# ZKVM_TEE_QEMU_IMAGE empty, on locally built tools and this machine's QEMU.
ZKVM_TEE_QEMU_IMAGE ?= zkvm-tee-qemu
e2e: eif $(if $(ZKVM_TEE_QEMU_IMAGE),qemu-image,qemu-tools) qemu-e2e

# The QEMU tools (tools/qemu) and a QEMU that they support, in one image.
qemu-image:
	docker buildx build --load --tag $(or $(ZKVM_TEE_QEMU_IMAGE),zkvm-tee-qemu) \
		--file tools/qemu/Dockerfile .

# The same tools, built locally: the launcher, and rust-vmm's vhost-device-vsock with the
# repository's change.
VSOCK := tools/qemu/target/vsock/vhost-device-vsock
qemu-tools: $(VSOCK)
	$(CARGO) build --manifest-path tools/qemu/Cargo.toml --locked $(CARGO_FLAGS) --release

# Fetched and built again only when the script, which names the revision, or the patch is newer
# than the binary.
$(VSOCK): tools/qemu/vsock/build.sh tools/qemu/vsock/vhost-device-vsock.patch
	sh tools/qemu/vsock/build.sh $(dir $@)

# The tests alone, on the EIFs and the image (or the tools) built before, as CI's end-to-end jobs
# run them, each for one zkVM (E2E_TESTS=qemu::risc0_). E2E_THREADS tests at a time, each with an
# enclave of 4096 MiB.
E2E_TESTS ?= qemu::
E2E_THREADS ?= 2
qemu-e2e:
	ZKVM_TEE_QEMU_IMAGE=$(ZKVM_TEE_QEMU_IMAGE) $(CARGO) test --manifest-path cli/Cargo.toml \
		--locked $(CARGO_FLAGS) --test e2e -- --include-ignored --test-threads $(E2E_THREADS) \
		$(E2E_TESTS)

# The same flows on a Nitro instance, and what needs one (cli/tests/e2e/nitro.rs): each zkVM's EIF
# in enclaves that nitro-cli runs one at a time, the AWS Nitro root, KMS sealing through the command
# line's relay. Set ZKVM_TEE_NITRO_RISC0_EIF, ZKVM_TEE_NITRO_SP1_EIF and
# ZKVM_TEE_NITRO_KMS_REGION (the region where the enclaves create their KMS keys, whose deletion
# the tests schedule with the AWS CLI unless ZKVM_TEE_NITRO_KEEP_KMS_KEYS is set), and the test
# Guests' ZKVM_TEE_RISC0_TEST_GUESTS and ZKVM_TEE_SP1_TEST_GUESTS unless they are in target/; it
# needs Foundry's anvil.
nitro-e2e:
	$(CARGO) test --manifest-path cli/Cargo.toml --locked $(CARGO_FLAGS) --test e2e \
		-- --include-ignored --test-threads 1 nitro::

# Separate production builds keep the coordinator free of executor/runtime features.
enclave:
	@set -eu; for zkvm in $(ZKVMS); do for package in nitro-enclave worker-bin; do \
		$(CARGO) build --manifest-path $$zkvm/enclave/Cargo.toml --locked $(CARGO_FLAGS) \
			--release -p zkvm-tee-$$zkvm-$$package; \
	done; done

# Reproducible Docker builds of the test Guests; records in target/risc0-test-guests (RISC Zero)
# and target/sp1-test-guests (SP1). The RISC Zero builder reads each Guest's metadata offline and
# builds it separately, so fetch the shared workspace first.
test-guests: risc0-test-guests sp1-test-guests

risc0-test-guests:
	$(CARGO) fetch --manifest-path risc0/test-guests/Cargo.toml --locked $(CARGO_FLAGS)
	$(CARGO) run --manifest-path risc0/test-guests/builder/Cargo.toml --locked $(CARGO_FLAGS) \
		--release

sp1-test-guests:
	$(CARGO) run --manifest-path sp1/test-guests/builder/Cargo.toml --locked $(CARGO_FLAGS) \
		--release

# Each zkVM's Nitro enclave image and its PCRs; see nitro/README.md.
eif:
	@set -eu; for zkvm in $(ZKVMS); do $(MAKE) -C nitro eif ZKVM=$$zkvm; done

# The registry and verifier contracts (Foundry; the Solidity libraries are git submodules).
contracts:
	cd contracts && $(FORGE) build

lint-contracts:
	cd contracts && $(FORGE) fmt --check
	cd contracts && $(FORGE) lint --deny warnings

# Foundry, contract/CLI integration on Anvil, and the CLI's unit tests with all its features and
# with none: only `ethereum` changes what they expect. Clippy checks each combination of features.
test-contracts: contracts
	cd contracts && $(FORGE) test
	$(CARGO) test --manifest-path contracts/integration/Cargo.toml --locked $(CARGO_FLAGS)
	$(CARGO) test --manifest-path cli/Cargo.toml --locked $(CARGO_FLAGS)
	$(CARGO) test --manifest-path cli/Cargo.toml --locked $(CARGO_FLAGS) --no-default-features

# The command line's bindings (`forge bind`), with the contracts' bytecode.
# Regenerate them after a change to these contracts.
bind: contracts
	cd contracts && $(FORGE) bind --module --skip-build --overwrite \
		$(foreach contract,$(BINDINGS),--select '^$(contract)$$') -b ../cli/src/contracts
	$(CARGO) fmt --manifest-path cli/Cargo.toml
