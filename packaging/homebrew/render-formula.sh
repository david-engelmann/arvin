#!/usr/bin/env bash
set -euo pipefail

if [[ $# -ne 2 ]]; then
  echo "usage: $0 <version> <sha256sums-file>" >&2
  exit 1
fi

VERSION="${1#v}"
SUMS_FILE="$2"

lookup_sha() {
  local target="$1"
  local archive="arvin-v${VERSION}-${target}.tar.gz"
  local digest
  digest="$(awk -v file="$archive" '{ sub(/\r$/, ""); if ($2 == file || $2 == ("*" file) || $2 == ("./" file)) { print $1; exit } }' "$SUMS_FILE")"
  if [[ -z "$digest" ]]; then
    echo "error: missing SHA256 for $archive in $SUMS_FILE" >&2
    exit 1
  fi
  printf '%s' "$digest"
}

SHA_MAC_ARM="$(lookup_sha aarch64-apple-darwin)"
SHA_MAC_X64="$(lookup_sha x86_64-apple-darwin)"
SHA_LINUX_ARM="$(lookup_sha aarch64-unknown-linux-gnu)"
SHA_LINUX_X64="$(lookup_sha x86_64-unknown-linux-gnu)"

cat <<EOF
class Arvin < Formula
  desc "Staged kill switch and safety ladder for autonomous agent runs"
  homepage "https://david-engelmann.github.io/arvin/"
  version "${VERSION}"
  license "MIT"

  on_macos do
    on_arm do
      url "https://github.com/david-engelmann/arvin/releases/download/v${VERSION}/arvin-v${VERSION}-aarch64-apple-darwin.tar.gz"
      sha256 "${SHA_MAC_ARM}"
    end
    on_intel do
      url "https://github.com/david-engelmann/arvin/releases/download/v${VERSION}/arvin-v${VERSION}-x86_64-apple-darwin.tar.gz"
      sha256 "${SHA_MAC_X64}"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/david-engelmann/arvin/releases/download/v${VERSION}/arvin-v${VERSION}-aarch64-unknown-linux-gnu.tar.gz"
      sha256 "${SHA_LINUX_ARM}"
    end
    on_intel do
      url "https://github.com/david-engelmann/arvin/releases/download/v${VERSION}/arvin-v${VERSION}-x86_64-unknown-linux-gnu.tar.gz"
      sha256 "${SHA_LINUX_X64}"
    end
  end

  def install
    bin.install "arvin"
  end

  test do
    assert_match "arvin #{version}", shell_output("#{bin}/arvin --version")
  end
end
EOF
