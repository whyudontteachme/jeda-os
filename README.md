# Jeda OS

> laptop lama, napas baru

Jeda OS adalah distro Linux open source berbasis Debian dengan desktop XFCE
yang ringan untuk laptop low-end ("laptop kentang"), dengan komponen
userspace Rust-first yang diganti bertahap.

## Keputusan inti
- Basis: Debian (trixie), package manager apt/dpkg, init systemd
- Desktop: XFCE + LightDM
- Build ISO: Debian live-build (`lb`)
- Bahasa komponen sendiri: Rust
- Logo: "Jeda Pause" (huruf J + simbol pause), palet sage/teal/sand/slate/rust
- Font: Plus Jakarta Sans (headline), Inter (body)

## Struktur repo
```
jeda-os/
├── auto/                  # konfigurasi live-build (lb config)
├── config/
│   ├── package-lists/     # daftar paket per kategori
│   ├── hooks/live/        # hook branding saat build
│   └── includes.chroot/   # file yang masuk ke sistem (wallpaper, os-release)
├── branding/              # logo & wallpaper sumber
├── crates/
│   └── jeda-welcome/      # komponen Rust pertama: welcome app
├── docs/                  # spesifikasi & catatan desain
└── scripts/               # script bantu build
```

## Build ISO
Butuh mesin Debian/Ubuntu dengan `live-build` terinstall:

```bash
sudo apt install live-build
./scripts/build-iso.sh
```

Hasil ISO ada di `live-image-amd64.hybrid.iso`. Tes dulu di VM
(QEMU/VirtualBox) sebelum install ke hardware beneran.

## Lisensi
Kode dan aset milik proyek Jeda OS: MIT (lihat LICENSE).
Paket Debian di dalam ISO tetap memakai lisensi masing-masing.

## Update dari desktop

Komponen Jeda diperbarui lewat repo apt resmi, tanpa unduh ISO baru. Panduan: [docs/update.md](docs/update.md)
