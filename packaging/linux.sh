#!/usr/bin/env bash
set -euo pipefail
mkdir -p dist pkg/{DEBIAN,usr/bin,usr/share/applications}
install -m755 target/release/kalk pkg/usr/bin/kalk
cat > pkg/DEBIAN/control <<CONTROL
Package: kalk-notebook
Version: 0.1.1
Architecture: amd64
Maintainer: almahari <almahari@users.noreply.github.com>
Depends: libc6 (>= 2.35), libgcc-s1, libgl1, libxkbcommon0, libx11-6, libxcursor1, libxi6, libxrandr2, libxkbcommon-x11-0
Description: Kalk live calculator notebook
CONTROL
cat > pkg/usr/share/applications/kalk.desktop <<DESKTOP
[Desktop Entry]
Type=Application
Name=Kalk
Exec=kalk
Icon=accessories-calculator
Categories=Utility;Calculator;
Terminal=false
DESKTOP
dpkg-deb --root-owner-group --build pkg dist/Kalk-Linux-amd64.deb
tar -C pkg/usr/bin -czf dist/Kalk-Linux-x86_64.tar.gz kalk
