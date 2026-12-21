# Update Jeda OS dari Desktop

Mulai v1.2.4, komponen Jeda OS (`jeda-welcome`, `jeda-setup`, `jeda-theme`, `jeda-potato`, `jeda-clean`)
didistribusikan sebagai paket `.deb` lewat repo apt resmi Jeda OS di GitHub Pages.
Kamu tidak perlu mengunduh ISO baru untuk memperbarui komponen Jeda —
cukup lewat `apt`, bareng update Debian.

## ISO v1.2.5 ke atas

Repo Jeda sudah terdaftar otomatis. Tinggal:

```bash
sudo apt update
sudo apt upgrade
```

## Sistem yang terinstall dari ISO v1.2.4 ke bawah

Tambahkan repo Jeda sekali saja:

```bash
echo 'deb [trusted=yes] https://whyudontteachme.github.io/jeda-os/repo ./' | sudo tee /etc/apt/sources.list.d/jeda.list
sudo apt update
sudo apt install jeda-welcome jeda-setup jeda-theme
```

Setelah itu, update berikutnya cukup `sudo apt update && sudo apt upgrade`.

## Catatan

- Repo: https://whyudontteachme.github.io/jeda-os/repo/ (daftar paket: `Packages`)
- Paket saat ini: `jeda-welcome`, `jeda-setup`, `jeda-theme`, `jeda-potato`, `jeda-clean` (versi 1.3.1)
- Tombol **"Cek & pasang update"** di jeda-welcome menjalankan apt yang sama.
- `trusted=yes` dipakai karena repo belum ditandatangani kunci GPG; paket
  diunduh lewat HTTPS dari GitHub Pages resmi proyek ini.
