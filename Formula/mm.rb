class Mm < Formula
  desc "Generate a Conventional Commit message from Git changes and commit it"
  homepage "https://github.com/loclv/mm"
  version "0.2.14"
  license "MIT"

  on_macos do
    on_arm do
      url "https://github.com/loclv/mm/releases/download/release-v0.2.14/mm-aarch64-apple-darwin.tar.gz"
      sha256 "f98779c972563cb1aece4e920875b5169a76ce1478687a13ae51717f95e9103e"
    end
    on_intel do
      url "https://github.com/loclv/mm/releases/download/release-v0.2.14/mm-x86_64-apple-darwin.tar.gz"
      sha256 "0007c170930b3482dc7c76d5fe78ebe1baa4073d016a0835f98de425a2396843"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/loclv/mm/releases/download/release-v0.2.14/mm-aarch64-unknown-linux-gnu.tar.gz"
      sha256 "ff28ac1312ada64039190271353b848323010fd1998b46b1dc8458adcb199663"
    end
    on_intel do
      url "https://github.com/loclv/mm/releases/download/release-v0.2.14/mm-x86_64-unknown-linux-gnu.tar.gz"
      sha256 "e9d309578a1d317613110bea432c5af6fca4e13491883287a2fe96fb5a6c6425"
    end
  end

  def install
    bin.install "mm"
  end

  test do
    assert_match "mm - commit with an automatically generated message", shell_output("#{bin}/mm --help")
  end
end
