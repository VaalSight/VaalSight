cask "vaalsight" do
  version "1.0.1"
  sha256 "988259a35a442b77ecde867c0d2010db84ef0fb0ac586d216e20dd2f5111e6ff"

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
