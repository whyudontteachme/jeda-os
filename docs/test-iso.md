# Tes ISO Jeda OS di VirtualBox

1. Unduh artifact `jeda-os-iso` dari halaman run Build ISO di tab
   Actions GitHub, ekstrak zip-nya sampai dapat
   `live-image-amd64.hybrid.iso` (sekitar 2 GB).
2. Install VirtualBox dari virtualbox.org kalau belum ada.
3. Di VirtualBox klik New: nama "Jeda OS", tipe Linux, versi
   Debian (64-bit). RAM 2048 MB (sengaja kecil, meniru laptop kentang),
   CPU 2 core.
4. Buat hard disk virtual baru 20 GB, dynamically allocated.
   Ini buat tes installer nanti; live session tidak butuh disk.
5. Settings VM > System > Motherboard: centang "Enable EFI"
   (laptop modern pakai UEFI; tes juga tanpa EFI kalau mau).
6. Settings > Storage: klik ikon CD kosong, pilih
   "Choose a disk file", arahkan ke file ISO Jeda OS.
7. Start VM. Di menu boot pilih entri live Jeda OS.
8. Tunggu sampai masuk desktop XFCE. User live: `jeda`.

## Checklist tes
- [ ] Boot sampai desktop tanpa error
- [ ] Desktop XFCE tampil, panel dan menu jalan
- [ ] Wallpaper Jeda OS tampil (kalau belum, catat: perlu setting
      xfconf di config)
- [ ] Internet jalan (ikon jaringan di panel, buka Firefox ESR)
- [ ] Suara dan kecerahan bisa diatur
- [ ] Terminal: `cat /etc/os-release` menunjukkan Jeda OS
- [ ] Terminal: `hostname` menunjukkan `jeda`
- [ ] Aplikasi bawaan kebuka: Thunar, Mousepad, LibreOffice
- [ ] Installer kebuka dari menu boot / desktop (jangan selesaikan
      install sebelum checklist live beres; install hanya ke disk
      virtual VM)

## Kalau bermasalah
- Layar hitam lama: tunggu 2-3 menit dulu; kalau tetap, matikan VM,
  naikkan RAM ke 4 GB dan coba lagi.
- Kernel panic / error boot: foto/screenshot layar error-nya,
  laporkan sebagai issue bug.
- Masuk ke layar login LightDM dan diminta password: user live
  seharusnya login otomatis; catat sebagai bug.
