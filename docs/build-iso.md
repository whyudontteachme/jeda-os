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

## Build dari Windows pakai VM

1. Install VirtualBox dari virtualbox.org (gratis).
2. Unduh ISO Debian netinst amd64 dari debian.org.
3. Buat VM baru: tipe Linux/Debian 64-bit, RAM 4-8 GB, CPU 2-4 core,
   disk virtual 40 GB (dynamically allocated), aktifkan EFI.
4. Pasang ISO Debian sebagai optical drive, nyalakan VM, install Debian:
   bahasa Indonesia, partisi guided pakai seluruh disk virtual,
   desktop XFCE saja (atau tanpa desktop kalau mau ramping),
   centang SSH server dan standard system utilities.
5. Di dalam VM, ikuti langkah build di atas (install live-build,
   clone repo, jalankan scripts/build-iso.sh).
6. Ambil ISO hasil build keluar VM: pakai Shared Folders VirtualBox
   (perlu Guest Additions) atau salin lewat jaringan:
   `scp jeda@<ip-vm>:~/jeda-os/live-image-amd64.hybrid.iso .`
   dari PowerShell Windows.
7. Tes ISO hasil build sebagai VM baru di VirtualBox sebelum ditulis ke USB.

Catatan: jangan build di WSL, live-build butuh akses root dan mount
yang sering bermasalah di sana. VM Debian penuh jauh lebih mulus.
