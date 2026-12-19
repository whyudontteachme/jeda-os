#!/bin/sh
set -e
cd "$(dirname "$0")/.."

if ! command -v lb >/dev/null 2>&1; then
    echo "live-build belum terinstall. Di Debian/Ubuntu: sudo apt install live-build" >&2
    exit 1
fi

# Salin aset branding ke dalam image
mkdir -p config/includes.chroot/usr/share/backgrounds/jeda
cp -f branding/wallpaper-gelap.webp config/includes.chroot/usr/share/backgrounds/jeda/ 2>/dev/null || true
cp -f branding/wallpaper-terang.webp config/includes.chroot/usr/share/backgrounds/jeda/ 2>/dev/null || true
cp -f branding/wallpaper-gelap.png config/includes.chroot/usr/share/backgrounds/jeda/ 2>/dev/null || true
cp -f branding/wallpaper-terang.png config/includes.chroot/usr/share/backgrounds/jeda/ 2>/dev/null || true
cp -f branding/logo.webp config/includes.chroot/usr/share/backgrounds/jeda/ 2>/dev/null || true

SUDO=""
[ "$(id -u)" -ne 0 ] && SUDO=sudo
$SUDO lb clean
$SUDO lb build
echo "Selesai: live-image-amd64.hybrid.iso"
