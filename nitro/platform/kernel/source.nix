# The enclave's kernel: a release of Linux's 6.18 longterm series. The SHA-256 is the one that
# kernel.org's signed sha256sums.asc gives for the tarball.
{ fetchurl }:
rec {
  version = "6.18.66";
  src = fetchurl {
    url = "https://cdn.kernel.org/pub/linux/kernel/v6.x/linux-${version}.tar.xz";
    sha256 = "ec20b4abccab56c0656ae93aa869d650b3436edb6a88cf557b66fb44911811a9";
  };
}
