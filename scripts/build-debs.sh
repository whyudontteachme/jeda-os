#!/bin/sh
set -eu
VERSION="${1:-1.3.0}"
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
Description: $desc
EOF
  dpkg-deb --build --root-owner-group "$root" "$OUT/${name}_${VERSION}_amd64.deb"
  rm -rf "$root"
}
make_deb jeda-welcome "libgtk-4-1" "Layar sambutan Jeda OS (Rust/GTK4)" crates/jeda-welcome/target/release/jeda-welcome config/includes.chroot/usr/share/applications/os.jeda.Welcome.desktop
make_deb jeda-setup "libgtk-4-1" "Wizard setup awal Jeda OS (Rust/GTK4)" crates/jeda-setup/target/release/jeda-setup config/includes.chroot/usr/share/applications/os.jeda.Setup.desktop
make_deb jeda-tema "xfconf" "Pengganti tema terang/gelap Jeda OS" config/includes.chroot/usr/bin/jeda-tema
cd "$OUT"
dpkg-scanpackages . /dev/null > Packages
gzip -kf Packages
ls -lh
