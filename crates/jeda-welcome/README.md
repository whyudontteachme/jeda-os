# jeda-welcome

Welcome app Jeda OS, komponen Rust pertama. GUI GTK4 yang ringan karena
memakai library sistem yang sudah ada di Debian, bukan bundel sendiri.

Fitur 0.2:
- Sambutan + tagline Jeda OS
- Info sistem ringkas (hostname, RAM total, uptime)
- Tombol cek update (membuka terminal dengan apt), pengaturan XFCE,
  dan tips hemat RAM
- Toggle "tampilkan saat login" (mengelola file autostart XDG)

## Build
Butuh GTK4 dev di Debian:

```bash
sudo apt install libgtk-4-dev pkg-config build-essential
cargo run --release
```
