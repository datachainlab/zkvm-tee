# nitro-cli in a container, to build EIFs without the Nitro CLI installed, at the version that the
# Makefile names (`NITRO_CLI`).
FROM amazonlinux:2023@sha256:c04a1012acc483977f61f7f91c28624a39a621e56a59781319a75dec528be9b6
ARG NITRO_CLI
RUN dnf install -y \
      "aws-nitro-enclaves-cli-${NITRO_CLI:?}-0.amzn2023" \
      "aws-nitro-enclaves-cli-devel-${NITRO_CLI:?}-0.amzn2023" \
 && dnf clean all \
 && mkdir -p /var/log/nitro_enclaves /output
WORKDIR /output
ENTRYPOINT ["nitro-cli"]
