class Arvin < Formula
  desc "Staged kill switch and safety ladder for autonomous agent runs"
  homepage "https://david-engelmann.github.io/arvin/"
  version "0.4.0"
  license "MIT"

  on_macos do
    on_arm do
      url "https://github.com/david-engelmann/arvin/releases/download/v0.4.0/arvin-v0.4.0-aarch64-apple-darwin.tar.gz"
      sha256 "b8a5819c8ec554434673a304e499a4535f025c723796ea48ec8e3fac3f7b589e"
    end
    on_intel do
      url "https://github.com/david-engelmann/arvin/releases/download/v0.4.0/arvin-v0.4.0-x86_64-apple-darwin.tar.gz"
      sha256 "7687e64a2e3d884988ff06d7452f5ba9c075179ac1e77caea98de6ee7e171b4b"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/david-engelmann/arvin/releases/download/v0.4.0/arvin-v0.4.0-aarch64-unknown-linux-gnu.tar.gz"
      sha256 "dcd64086a7e9d6a4e3ae35d423c746f4242e43866d5681c6406817a74434f81a"
    end
    on_intel do
      url "https://github.com/david-engelmann/arvin/releases/download/v0.4.0/arvin-v0.4.0-x86_64-unknown-linux-gnu.tar.gz"
      sha256 "87c72a70509320430c5a21fdf776962365ff373ad95f2d2e75d5d00073f74cf0"
    end
  end

  def install
    bin.install "arvin"
  end

  test do
    assert_match "arvin #{version}", shell_output("#{bin}/arvin --version")
  end
end
