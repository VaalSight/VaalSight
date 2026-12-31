cask "vaalsight" do
  version "1.0.0"
  sha256 "e89fb8ec3b899d5a8360b81043206477c38b6d764a0311af4ba100183095e17e"

  url "https://github.com/VaalSight/VaalSight/releases/download/v#{version}/VaalSight-macOS-arm64"
  name "VaalSight"
  desc "Pure-Rust, zero-dependency overlay for Path of Exile 2 (0% idle GPU/VRAM)"
  homepage "https://github.com/VaalSight/VaalSight"

  depends_on macos: ">= :ventura"
  depends_on arch: :arm64

  binary "VaalSight-macOS-arm64", target: "vaalsight"

  caveats <<~EOS
    To enable global hotkeys & clipboard overlay over Path of Exile 2 (Metal):
      System Settings -> Privacy & Security -> Accessibility & Input Monitoring -> enable VaalSight.
    For read-only LAN Companion mode:
      vaalsight --companion --serve 0.0.0.0:47820
  EOS
end
