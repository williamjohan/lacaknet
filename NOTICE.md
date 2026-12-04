# Pemberitahuan

LacakNet © 2026 willjon. Kode sumber dilisensikan di bawah **GNU General Public License v3.0** (lihat `LICENSE`).

## Nama dan logo

Nama **LacakNet**, wordmark, dan logo (kaca pembesar dengan garis ping, di `assets/brand/` dan `src-tauri/icons/`)
dibuat khusus untuk proyek ini. Kamu boleh memakainya untuk merujuk ke LacakNet. Versi modifikasi yang
disebarkan ulang harus memakai nama dan ikon lain, supaya pengguna tidak tertukar dengan rilis resmi.

## Pihak ketiga

- **Cloudflare**, **WARP**, dan **1.1.1.1** adalah merek Cloudflare, Inc. **Google Public DNS**, **Quad9**, dan **AdGuard DNS**
  adalah milik pemiliknya masing-masing. LacakNet tidak berafiliasi dengan mereka; nama-nama itu hanya dipakai untuk
  menyebut layanan yang diatur atau dideteksi aplikasi. Hal yang sama berlaku untuk nama penyedia VPN yang dikenali (Proton VPN, NordVPN, dll.).
- LacakNet tidak menyertakan `warp-cli` atau klien WARP; aplikasi hanya memanggil klien yang sudah dipasang pengguna.
- Antarmuka memakai font bawaan Windows; tidak ada font yang ikut dibundel.
- Pustaka Rust dan JavaScript (Tauri, rustls, ring, serde, windows-sys, winreg, dan dependensinya) memakai lisensi
  MIT, Apache-2.0, ISC, BSD, atau CDLA-Permissive-2.0 (`webpki-roots`), yang semuanya bisa dipakai bersama GPL-3.0.
  Daftar lengkap ada di `src-tauri/Cargo.lock` dan `package-lock.json`.
