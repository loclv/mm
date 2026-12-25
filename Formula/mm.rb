class Mm < Formula
  desc "Generate a Conventional Commit message from Git changes and commit it"
  homepage "https://github.com/loclv/mm"
  version "0.2.15"
  license "MIT"

  on_macos do
    on_arm do
      url "https://github.com/loclv/mm/releases/download/release-v0.2.15/mm-aarch64-apple-darwin.tar.gz"
      sha256 "8dbd0acc6cf30a8c77b7eee6ad0261885a4c089f1766129581700aa6cb892e6c"
    end
    on_intel do
      url "https://github.com/loclv/mm/releases/download/release-v0.2.15/mm-x86_64-apple-darwin.tar.gz"
      sha256 "c90908fe3b333abd0da8a11f84cc97d84667c237416aafa4d7a24e9b856d2d40"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/loclv/mm/releases/download/release-v0.2.15/mm-aarch64-unknown-linux-gnu.tar.gz"
      sha256 "711aa9c71ad7b6185480c2aaf8a167dfe39e25eeccecfd6e7642c254e23aae35"
    end
    on_intel do
      url "https://github.com/loclv/mm/releases/download/release-v0.2.15/mm-x86_64-unknown-linux-gnu.tar.gz"
      sha256 "30c5639240b5e3d1455dbac76fb50c0cfb7206de53fa759f38d17703a8e284eb"
    end
  end

  def install
    bin.install "mm"
  end

  test do
    assert_match "mm - commit with an automatically generated message", shell_output("#{bin}/mm --help")
  end
end
