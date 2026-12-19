# Cara Build ISO Jeda OS

Panduan langkah demi langkah membangun ISO Jeda OS dari repo ini
memakai Debian `live-build`.

## Syarat
- Mesin build Debian 13 (trixie) atau Ubuntu terbaru, boleh VM.
  live-build paling mulus di Debian; di Ubuntu kadang perlu penyesuaian.
- Ruang disk kosong minimal 20 GB (cache paket + chroot + ISO).
- RAM 4 GB atau lebih, koneksi internet buat unduh paket Debian.
- Arsitektur amd64 (config saat ini).

## 1. Install alat build
```bash
sudo apt update
sudo apt install live-build git
```

## 2. Clone repo
```bash
git clone https://github.com/whyudontteachme/jeda-os.git
cd jeda-os
```

## 3. Build ISO
```bash
chmod +x scripts/build-iso.sh auto/config auto/build auto/clean
./scripts/build-iso.sh
```

Script itu menyalin wallpaper/logo ke dalam image, lalu menjalankan
`sudo lb clean` dan `sudo lb build`. Build pertama lama (unduh ratusan
paket); build berikutnya lebih cepat karena cache.

Hasilnya: `live-image-amd64.hybrid.iso` di folder repo.

## 4. Tes di VM dulu (jangan langsung install)
```bash
sudo apt install qemu-system-x86
qemu-system-x86_64 -m 2048 -cdrom live-image-amd64.hybrid.iso
```
Cek: bisa boot ke XFCE, login live jalan, WiFi terdeteksi,
installer bisa dibuka.

## 5. Tulis ke USB (kalau sudah yakin)
```bash
lsblk   # pastikan nama device USB, contoh /dev/sdX
sudo dd if=live-image-amd64.hybrid.iso of=/dev/sdX bs=4M status=progress oflag=sync
```
Hati-hati: `dd` menghapus isi device tujuan. Salah device = data hilang.

## Kalau build gagal
- Paket tidak ditemukan: cek ejaan di `config/package-lists/*.list.chroot`,
  pastikan paket ada di Debian trixie (packages.debian.org).
- `lb` komplain soal config: jalankan `sudo lb clean --purge`, lalu build lagi.
- Kehabisan disk: hapus folder `cache/`, `chroot/`, `binary/` (hasil build,
  aman dihapus, sudah masuk .gitignore).
- Simpan log error terakhir dan laporkan sebagai issue dengan label bug.

## Catatan
- Config ada di `auto/config`: Debian trixie, amd64, ISO hybrid,
  installer live, firmware non-free, tanpa recommends biar ramping.
- Daftar paket: `config/package-lists/` (base, desktop XFCE, aplikasi).
- Branding saat build: `config/hooks/live/0100-jeda-branding.hook.chroot`.
