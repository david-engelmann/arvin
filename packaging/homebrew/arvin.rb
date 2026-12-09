class Arvin < Formula
  desc "Staged kill switch and safety ladder for autonomous agent runs"
  homepage "https://david-engelmann.github.io/arvin/"
  version "0.4.0"
  license "MIT"

  # Release formula template; fill per-target sha256 values from the published SHA256SUMS.txt.
  on_macos do
    if Hardware::CPU.arm?
      url "https://github.com/david-engelmann/arvin/releases/download/v0.4.0/arvin-v0.4.0-aarch64-apple-darwin.tar.gz"
      sha256 "0000000000000000000000000000000000000000000000000000000000000000"
    else
      url "https://github.com/david-engelmann/arvin/releases/download/v0.4.0/arvin-v0.4.0-x86_64-apple-darwin.tar.gz"
      sha256 "0000000000000000000000000000000000000000000000000000000000000000"
    end
  end

  on_linux do
    if Hardware::CPU.arm?
      url "https://github.com/david-engelmann/arvin/releases/download/v0.4.0/arvin-v0.4.0-aarch64-unknown-linux-gnu.tar.gz"
      sha256 "0000000000000000000000000000000000000000000000000000000000000000"
    else
      url "https://github.com/david-engelmann/arvin/releases/download/v0.4.0/arvin-v0.4.0-x86_64-unknown-linux-gnu.tar.gz"
      sha256 "0000000000000000000000000000000000000000000000000000000000000000"
    end
  end

  def install
    bin.install "arvin"
  end

  test do
    assert_match "arvin #{version}", shell_output("#{bin}/arvin --version")
  end
end
