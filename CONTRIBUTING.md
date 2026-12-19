# Kontribusi ke Jeda OS

Makasih udah mau bantu! Jeda OS itu distro Debian + XFCE ringan buat
laptop low-end, dengan komponen Rust-first.

## Cara mulai
1. Fork repo ini, buat branch dari `main`.
2. Untuk komponen Rust: `cargo check` di folder crate terkait.
3. Untuk config ISO: perubahan paket ada di `config/package-lists/`,
   hook branding di `config/hooks/live/`.
4. Buka pull request dengan penjelasan singkat: apa yang berubah dan kenapa.

## Prinsip
- Ringan dulu: jangan tambah paket berat tanpa alasan kuat.
- Ramah laptop lama: tes di RAM 2-4 GB kalau bisa.
- Bahasa dokumentasi: Indonesia santai tapi jelas.
