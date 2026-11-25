# Reproducible EIF of a zkvm-tee Nitro enclave, one per zkVM. See README.md.
.DEFAULT_GOAL := eif
.PHONY: context image eif-builder eif clean

ROOT        := $(abspath ..)
ifeq ($(wildcard $(ROOT)/$(ZKVM)/enclave/Cargo.toml),)
$(error ZKVM must name a zkVM with an enclave workspace, ZKVM/enclave: risc0 or sp1)
endif
BUILD       ?= $(abspath build/$(ZKVM))
CONTEXT     := $(BUILD)/context
# The shared libraries that an enclave is built from: not the host's.
SHARED      := attest coordinator enclave exec-commons kms nitro protocol types worker
# What the enclave is built from, and nothing else: those libraries, the zkVM's own (its claims,
# its core and its adapter) and its enclave workspace. The root's and the zkVM's workspace
# manifests are there for the libraries' inherited settings.
SOURCES     := Cargo.toml rust-toolchain.toml $(addprefix crates/,$(SHARED)) $(ZKVM)/Cargo.toml \
	$(addprefix $(ZKVM)/crates/,$(ZKVM) core exec) \
	$(addprefix $(ZKVM)/enclave/,Cargo.toml Cargo.lock coordinator worker)
# A tag of the build directory's own, so that builds from other trees at the same time do not
# take each other's image.
IMAGE       ?= zkvm-tee-$(ZKVM)-nitro-enclave:$(shell printf %s '$(BUILD)' | sha256sum | cut -c1-12)
# A version that Amazon Linux 2023 packages. Its kernel and bootstrap files go into the EIF, so
# they determine PCR1 and enter PCR0.
NITRO_CLI   := 1.5.0
EIF_BUILDER := zkvm-tee-eif-builder:$(NITRO_CLI)
EIF         := $(BUILD)/zkvm-tee-nitro-enclave.eif
PCRS        := $(abspath $(ZKVM)/pcrs.json)
# The three PCRs of an EIF's description, if it is one document and each of them is the 96 hex
# digits of a SHA-384 digest; nothing otherwise.
PCRS_OF     := select(length == 1) | .[0].Measurements | {PCR0, PCR1, PCR2} \
	| select(all(.[]; type == "string" and length == 96 and (test("[^0-9a-f]") | not)))
BUILD_FLAGS ?=
# The EIF's ramdisk records file times, so they enter the PCRs; a constant keeps the PCRs a
# function of the sources alone, whatever the environment exports.
SOURCE_DATE_EPOCH := 0

# No test is built, so the packages' `tests` directories, with their data, stay out.
context:
	rm -rf $(CONTEXT)
	mkdir -p $(CONTEXT)/.cargo
	cd $(ROOT) && cp -r --parents $(SOURCES) $(CONTEXT)/
	find $(CONTEXT) -type d -name tests -prune -exec rm -r {} +
	cd $(CONTEXT) && cargo vendor --manifest-path $(ZKVM)/enclave/Cargo.toml --locked \
	  --versioned-dirs vendor > .cargo/config.toml

# Timestamps cannot be rewritten while the image is unpacked into the store, so the image goes
# to a tarball first.
image: context
	docker buildx build $(BUILD_FLAGS) --platform linux/amd64 -f docker/$(ZKVM).Dockerfile \
	  --build-arg SOURCE_DATE_EPOCH=$(SOURCE_DATE_EPOCH) \
	  --output type=docker,name=$(IMAGE),dest=$(BUILD)/image.tar,rewrite-timestamp=true $(CONTEXT)
	docker load -i $(BUILD)/image.tar
	sha256sum $(BUILD)/image.tar

eif-builder:
	docker build --build-arg NITRO_CLI=$(NITRO_CLI) -t $(EIF_BUILDER) \
	  -f docker/eif-builder.Dockerfile docker

# The PCRs go through a file of the build, so that the committed ones change only once all three
# are extracted.
eif: image eif-builder
	docker run --rm -v /var/run/docker.sock:/var/run/docker.sock -v $(BUILD):/output \
	  $(EIF_BUILDER) build-enclave --docker-uri $(IMAGE) --output-file /output/$(notdir $(EIF))
	docker run --rm -v $(BUILD):/output $(EIF_BUILDER) describe-eif \
	  --eif-path /output/$(notdir $(EIF)) > $(BUILD)/describe-eif.json
	mkdir -p $(dir $(PCRS))
	jq -se '$(PCRS_OF)' $(BUILD)/describe-eif.json > $(BUILD)/pcrs.tmp
	mv $(BUILD)/pcrs.tmp $(PCRS)
	sha256sum $(EIF)

clean:
	rm -rf $(BUILD)
