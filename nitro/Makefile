# Reproducible EIF of a zkvm-tee Nitro enclave, one per zkVM. See README.md.
.DEFAULT_GOAL := eif
.PHONY: context image eif kernel-config platform-check clean

ROOT        := $(abspath ..)
# Every target but kernel-config and platform-check is for one zkVM.
ifneq ($(filter-out kernel-config platform-check,$(or $(MAKECMDGOALS),$(.DEFAULT_GOAL))),)
ifeq ($(wildcard $(ROOT)/$(ZKVM)/enclave/Cargo.toml),)
$(error ZKVM must name a zkVM with an enclave workspace, ZKVM/enclave: risc0 or sp1)
endif
endif
BUILD       ?= $(abspath build/$(ZKVM))
CONTEXT     := $(BUILD)/context
# The shared libraries that an enclave is built from: not the host's.
SHARED      := attest coordinator enclave exec-commons kms nitro protocol types worker
# What the enclave is built from, and nothing else: those libraries, the zkVM's own (its claims,
# its core and its adapter) and its enclave workspace. The root's and the zkVM's workspace
# manifests are there for the libraries' inherited settings, rust-toolchain.toml for the toolchain.
SOURCES     := Cargo.toml rust-toolchain.toml $(addprefix crates/,$(SHARED)) $(ZKVM)/Cargo.toml \
	$(addprefix $(ZKVM)/crates/,$(ZKVM) core exec) \
	$(addprefix $(ZKVM)/enclave/,Cargo.toml Cargo.lock coordinator worker)
IMAGE       := zkvm-tee-$(ZKVM)-nitro-enclave
# Nix builds the EIF's platform (platform/: the kernel, its command line, the init, the ramdisks and
# eif_build) and the EIF, in this container, with the store in a Docker volume that builds share.
# Docker fills a volume with the image's store only when the volume is empty, so the volume is
# named after the image: the volume of another image would keep that image's Nix.
NIX         := nixos/nix:2.36.0@sha256:746280551ddc1c72177d1a597c05eacac86dfaa18d5d649bf86411278bcd5470
NIX_STORE   ?= zkvm-tee-nix-$(lastword $(subst :, ,$(NIX)))
NIX_RUN      = docker volume create $(NIX_STORE) > /dev/null \
	&& docker run --rm -v $(NIX_STORE):/nix -v $(CURDIR):/src/nitro:ro
OWNER       := $(shell id -u):$(shell id -g)
EIF         := $(BUILD)/zkvm-tee-nitro-enclave.eif
PCRS        := $(abspath $(ZKVM)/pcrs.json)
EIF_SHA256  := $(abspath $(ZKVM)/eif.sha256)
# The three PCRs of an EIF's description (nitro-cli describe-eif's `Measurements`), if it is one
# document and each of them is the 96 hex digits of a SHA-384 digest; nothing otherwise.
PCRS_OF     := select(length == 1) | .[0].Measurements | {PCR0, PCR1, PCR2} \
	| select(all(.[]; type == "string" and length == 96 and (test("[^0-9a-f]") | not)))
BUILD_FLAGS ?=
# The image records file times, and a build may write the time into a binary; a constant keeps the
# image a function of the sources alone, whatever the environment exports.
SOURCE_DATE_EPOCH := 0
DOCKER_BUILD = docker buildx build $(BUILD_FLAGS) --platform linux/amd64 \
	-f docker/$(ZKVM).Dockerfile --build-arg SOURCE_DATE_EPOCH=$(SOURCE_DATE_EPOCH)

# No test is built, so the packages' `tests` directories, with their data, stay out.
context:
	rm -rf $(CONTEXT)
	mkdir -p $(CONTEXT)/.cargo
	cd $(ROOT) && cp -r --parents $(SOURCES) $(CONTEXT)/
	find $(CONTEXT) -type d -name tests -prune -exec rm -r {} +
	cd $(CONTEXT) && cargo vendor --manifest-path $(ZKVM)/enclave/Cargo.toml --locked \
	  --versioned-dirs vendor > .cargo/config.toml

# The image goes to two tarballs, which the EIF's build reads: the image, of which it takes the
# configuration, and the image's file system, with its layers applied. The second build takes the
# first's steps from BuildKit's cache, or with --no-cache runs them again, to the same file system
# since the build is reproducible; it has no attestation, which the tar exporter would write as a
# file into the file system. BuildKit rewrites the layers' file times as it writes them to the
# image's tarball.
image: context
	$(DOCKER_BUILD) \
	  --output type=docker,name=$(IMAGE),dest=$(BUILD)/image.tar,rewrite-timestamp=true $(CONTEXT)
	$(DOCKER_BUILD) --provenance=false --sbom=false --output type=tar,dest=$(BUILD)/rootfs.tar \
	  $(CONTEXT)
	sha256sum $(BUILD)/image.tar

# The EIF of the image on the platform (eif.nix), its PCRs, which eif_build gives, under
# `Measurements` as in nitro-cli describe-eif's output, and its SHA-256, in sha256sum's format. The
# EIF, its description, and the committed PCRs and digest replace the previous ones only once
# the PCRs are extracted and the digest is written.
eif: image
	$(NIX_RUN) -v $(BUILD):/build $(NIX) sh -euc ' \
	  nix-build /src/nitro/eif.nix --arg image /build/image.tar --arg rootfs /build/rootfs.tar \
	    --argstr name $(IMAGE) --out-link /tmp/eif --cores 0 --max-jobs auto; \
	  cp /tmp/eif/image.eif /build/eif.tmp; \
	  cp /tmp/eif/pcrs.json /build/eif-pcrs.json; \
	  chown $(OWNER) /build/eif.tmp /build/eif-pcrs.json'
	jq '{Measurements: .}' $(BUILD)/eif-pcrs.json > $(BUILD)/describe-eif.tmp
	mkdir -p $(dir $(PCRS))
	jq -se '$(PCRS_OF)' $(BUILD)/describe-eif.tmp > $(PCRS).tmp
	cd $(BUILD) && digest=$$(sha256sum eif.tmp) && \
	  printf '%s  %s\n' "$${digest%% *}" $(notdir $(EIF)) > $(EIF_SHA256).tmp
	mv $(BUILD)/eif.tmp $(EIF)
	mv $(BUILD)/describe-eif.tmp $(BUILD)/describe-eif.json
	mv $(PCRS).tmp $(PCRS)
	mv $(EIF_SHA256).tmp $(EIF_SHA256)
	cat $(EIF_SHA256)

# The kernel configuration that platform/kernel/config.fragment makes, into platform/kernel/config,
# against which the build checks the kernel's configuration.
kernel-config:
	$(NIX_RUN) -v $(CURDIR)/platform/kernel:/out $(NIX) sh -euc ' \
	  nix-build /src/nitro/platform -A kernelConfig --out-link /tmp/config; \
	  cp /tmp/config /out/config.tmp; \
	  chown $(OWNER) /out/config.tmp'
	mv platform/kernel/config.tmp platform/kernel/config

# The platform's checks that build no EIF: the diagnostic EIF (diag/) evaluates, and the image's
# ramdisk and image-config.jq pass their tests (platform/tests.nix).
platform-check:
	$(NIX_RUN) $(NIX) sh -euc ' \
	  nix-instantiate /src/nitro/diag > /dev/null; \
	  nix-build /src/nitro/platform/tests.nix --no-out-link'

clean:
	rm -rf $(BUILD)
