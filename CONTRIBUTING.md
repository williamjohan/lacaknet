# Berkontribusi

Terima kasih sudah mau membantu LacakNet.

- **Lapor bug atau usul fitur**: buka *Issue*, atau pakai tombol **Masukan** di aplikasi. Sertakan versi LacakNet,
  versi Windows, dan langkah untuk mengulang masalahnya. Info diagnostik bisa disalin dari aplikasi (Masukan → info diagnostik).
- **Celah keamanan**: jangan lewat Issue publik, lihat `SECURITY.md`.
- **Pull request**: untuk perubahan besar, buka Issue dulu supaya arahnya disepakati.
  - Jalankan `cd src-tauri; cargo test` sebelum mengirim.
  - Teks UI selalu dua bahasa (Indonesia + English) di `ui/i18n.js`.
  - Aktifkan hook yang menolak commit berisi credential: `git config core.hooksPath .githooks`.
  - Bingkai bahasa: LacakNet *mencari tahu kenapa* koneksi gagal *lalu memperbaikinya*. Jangan menulis "tembus blokir".

Dengan mengirim kontribusi, kamu setuju kontribusimu dilisensikan di bawah GPL-3.0 seperti sisa proyek.
