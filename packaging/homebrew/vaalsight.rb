cask "vaalsight" do
  version "1.0.0"
  sha256 :no_check # Replace with VaalSight-macOS-arm64 SHA-256 after first tagged GitHub Release

  url "https://github.com/VaalSight/VaalSight/releases/download/v#{version}/VaalSight-macOS-arm64"
  name "VaalSight"
  desc "Native zero-dependency Rust overlay for Path of Exile 2 (0% GPU/VRAM, 100% GGG ToS)"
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
