#!/bin/sh
set -eu
VERSION="${1:-1.3.1}"
OUT="${2:-site/repo}"
mkdir -p "$OUT"
make_deb() {
  name="$1"; depends="$2"; desc="$3"; shift 3
  root="$(mktemp -d)"
  mkdir -p "$root/DEBIAN" "$root/usr/bin" "$root/usr/share/applications"
  for f in "$@"; do
    case "$f" in
      *.desktop) cp "$f" "$root/usr/share/applications/" ;;
      *) cp "$f" "$root/usr/bin/"; chmod +x "$root/usr/bin/$(basename "$f")" ;;
    esac
  done
  cat > "$root/DEBIAN/control" <<EOF
Package: $name
Version: $VERSION
Section: utils
Priority: optional
Architecture: amd64
Maintainer: Jeda OS <whyudontteachme@users.noreply.github.com>
Depends: $depends
${EXTRA:-}Description: $desc
EOF
  dpkg-deb --build --root-owner-group "$root" "$OUT/${name}_${VERSION}_amd64.deb"
  rm -rf "$root"
}
make_deb jeda-welcome "libgtk-4-1" "Jeda OS welcome screen (Rust/GTK4)" crates/jeda-welcome/target/release/jeda-welcome config/includes.chroot/usr/share/applications/os.jeda.Welcome.desktop
make_deb jeda-setup "libgtk-4-1" "Jeda OS initial setup wizard (Rust/GTK4)" crates/jeda-setup/target/release/jeda-setup config/includes.chroot/usr/share/applications/os.jeda.Setup.desktop
EXTRA="Provides: jeda-tema
Replaces: jeda-tema
Conflicts: jeda-tema
" make_deb jeda-theme "xfconf" "Jeda OS light/dark theme switcher" config/includes.chroot/usr/bin/jeda-theme config/includes.chroot/usr/bin/jeda-tema
make_deb jeda-potato "xfconf" "Jeda OS Potato Mode for low-end laptops" config/includes.chroot/usr/bin/jeda-potato
make_deb jeda-clean "apt" "Jeda OS cache cleaner" config/includes.chroot/usr/bin/jeda-clean
cd "$OUT"
dpkg-scanpackages . /dev/null > Packages
gzip -kf Packages
ls -lh
