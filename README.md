# LacakNet

[![Rilis](https://img.shields.io/github/v/release/williamjohan/lacaknet)](https://github.com/williamjohan/lacaknet/releases/latest)
[![Unduhan](https://img.shields.io/github/downloads/williamjohan/lacaknet/total)](https://github.com/williamjohan/lacaknet/releases)
[![Lisensi: GPL-3.0](https://img.shields.io/github/license/williamjohan/lacaknet)](LICENSE)

Aplikasi desktop Windows untuk **mengganti DNS dan menyalakan VPN gratis (Cloudflare WARP) dengan satu klik**, plus **"dokter koneksi"** yang menjelaskan *kenapa* sebuah situs atau server game tidak bisa dibuka dan cara memperbaikinya.

Dibuat oleh **willjon** (sebelumnya bernama NetToggle). Unduh di [lacaknet.vercel.app](https://lacaknet.vercel.app) atau halaman [Releases](https://github.com/williamjohan/lacaknet/releases/latest). Gratis untuk komunitas game, termasuk pemain private server (Ragnarok, Lineage, RF, MU, Minecraft, dan lainnya).

## Fitur

- **Secure DNS**: pilih Cloudflare, Google, Quad9, atau AdGuard, atau kembali ke DNS bawaan jaringan. IPv4 dan IPv6 sama-sama diatur, supaya tidak ada kebocoran lewat DNS IPv6 dari router.
- **WARP VPN**: sambung atau putus Cloudflare WARP (memakai `warp-cli`). Kalau WARP belum terpasang, ada tombol untuk mengunduhnya.
- **Target scan**: ketik URL atau domain, lalu aplikasi akan:
  - membandingkan jawaban DNS sistem dengan DNS bersih (DNS-over-HTTPS, dengan cadangan UDP);
  - membuka koneksi TLS sungguhan ke kedua IP, sehingga halaman blokir (Fortinet, Internet Positif, dll.) ketahuan dari sertifikatnya;
  - memberi kesimpulan (*Bisa diakses / Diblokir lewat DNS / Sertifikat bermasalah / Tidak terjangkau*), latensi, dan tombol perbaikan sekali klik.
- **Tes port server game**: ketik `host:port` (mis. `server.com:6900`) untuk tes TCP murni.
- **Server Saya**: simpan server game atau situs patch dengan nama sendiri (mis. "RO Komunitas · Login"), lalu cek semuanya sekali klik. Status terakhir (ONLINE / BLOKIR DNS / TAK TERJANGKAU) tetap tersimpan.
- **Bagikan daftar server**: tombol *Bagikan* menyalin kode `LN1.…`; anggota komunitas cukup menempelkannya di kolom scan untuk mengimpor semua server.
- **Kabari kalau online**: ikon lonceng di Server Saya. LacakNet mengecek tiap 1 menit (tetap jalan di tray saat jendela ditutup) dan memunculkan notifikasi Windows saat server kembali online.
- **Monitor ping**: 30 detik koneksi TCP ke server; grafik, rata-rata, jitter, persentase gagal, dan kesimpulan "layak main".
- **Cek rute**: traceroute ringkas (ICMP, tanpa admin) untuk melihat koneksi berhenti di jaringan lokal, ISP, atau dekat server.
- **Ramah jaringan kantor/kampus**: kalau sertifikat gagal terhadap root publik tapi dipercaya Windows, hasilnya "Bisa diakses (HTTPS diperiksa)", bukan error palsu.
- **Auto-update** bertanda tangan, dari repo rilis publik.
- **Salin laporan**: hasil scan menjadi teks siap tempel ke grup komunitas atau ke admin server.
- **Tes kecepatan DNS**: mengukur semua provider (dan DNS jaringan) dari lokasi pengguna, lalu menandai yang tercepat.
- **Uninstall bersih**: DNS dikembalikan ke Auto saat aplikasi dihapus (tidak saat update).
- **Dukung**: tombol donasi Saweria.
- Izin administrator **hanya diminta saat mengubah DNS** (lewat proses helper UAC). Scan dan WARP berjalan tanpa hak admin.

- **Deteksi VPN**: mengenali VPN yang disambungkan dari aplikasi lain (Proton VPN, NordVPN, WireGuard, OpenVPN, VPN kantor, dll.), apakah semua trafik lewat VPN itu, dan "terlihat dari" negara mana. LacakNet tidak mengontrol VPN.
- **Enkripsi DNS (Windows 11)**: saat Secure DNS menyala, DNS-over-HTTPS bawaan Windows ikut diaktifkan, jadi provider tidak bisa memalsukan jawaban DNS.
- **Menu tray**: nyalakan/matikan Secure DNS dan WARP tanpa membuka jendela.
- **Bagikan lewat link**: tombol Bagikan menyalin link `lacaknet.vercel.app/s/...`; link atau kode bisa ditempel di kolom scan.
- **Log crash & masukan**: catatan error hanya di PC pengguna (`%LOCALAPPDATA%\LacakNet\logs`), formulir Masukan di aplikasi yang mengirim langsung ke Google Sheet owner lewat web (info diagnostik opsional, bisa dilihat dulu).
- **Segera hadir**: sneak peek fitur berikutnya, diambil dari `feed.json` di web (bisa diubah tanpa update aplikasi).
- **Tombol "?" di setiap fitur**: penjelasan singkat untuk orang awam (status, DNS vs WARP vs VPN, scan, alat, Server Saya).
- **Dua bahasa & dua tema**: Indonesia/English dan gelap/terang, dari tombol di title bar.

## Kompatibilitas

Windows 10 (1803+) dan Windows 11, x64. Installer otomatis memasang WebView2 kalau belum ada (sudah bawaan di Windows 11).

## Pengembangan

Prasyarat: Rust (stable) dan Node.js.

```powershell
npm install
npm run dev        # jalankan aplikasi (debug)
npm run build      # build rilis + installer NSIS
```

Installer: `src-tauri/target/release/bundle/nsis/LacakNet_<versi>_x64-setup.exe`

Perintah CLI untuk debug (pakai build debug supaya ada konsol):

```powershell
src-tauri\target\debug\lacaknet.exe --state
src-tauri\target\debug\lacaknet.exe --diagnose play.contohserver.com:6900
src-tauri\target\debug\lacaknet.exe --bench
src-tauri\target\debug\lacaknet.exe --trace 1.1.1.1
src-tauri\target\debug\lacaknet.exe --exit      # IP publik + negara yang terlihat oleh situs
```

Rilis bertanda tangan (untuk auto-update): `powershell -ExecutionPolicy Bypass -File scripts\release.ps1 -Version 1.0.1 -Notes "Apa yang baru"` (`-Version` menaikkan versi di `tauri.conf.json`, `Cargo.toml`, dan `package.json` sekaligus). Butuh kunci di `%USERPROFILE%\.tauri\lacaknet.key` (**jangan hilang dan jangan di-commit**: tanpa kunci ini pengguna lama tidak bisa menerima update). Hasilnya di `dist\release\v<versi>\`: upload installer, salinan `_update.exe` (dipakai auto-update, supaya hitungan unduhan installer tetap murni), dan `latest.json` ke rilis bertag `v<versi>` di repo publik `lacaknet`.

Tes: `cd src-tauri; cargo test` (tes jaringan: `cargo test -- --include-ignored`).

Preview UI di browser tanpa backend: buka `ui/index.html?scene=ok` atau `?scene=blocked`, tambah `&servers=1` untuk contoh Server Saya, `&tools=1` ping + rute, `&update=1` banner update, `&support=1` jendela donasi, `&help=status|dns|warp|scan|tools|saved` panel "?", `&vpn=1` VPN terdeteksi, `&plain=1` DNS belum terenkripsi, `&peek=1&feed=1` sneak peek dari web, `&fb=1` / `&crash=1` dialog masukan (memakai data mock).

## Keamanan repo

Jangan pernah commit credential. Kunci tanda tangan update ada di luar repo (`%USERPROFILE%\.tauri\lacaknet.key`). Setelah clone, aktifkan hook yang menolak commit berisi kunci/token:

```powershell
git config core.hooksPath .githooks
```

## Struktur

| Path | Isi |
|---|---|
| `src-tauri/src/dns.rs` | Baca adapter aktif (GetAdaptersAddresses), deteksi mode DNS, apply via `netsh` |
| `src-tauri/src/diag.rs` | Parsing target, resolver sistem/DoH/UDP, probe TCP+TLS, logika kesimpulan |
| `src-tauri/src/warp.rs` | Kontrol `warp-cli` |
| `src-tauri/src/log.rs` | Log crash & error lokal, info diagnostik |
| `src-tauri/src/vpn.rs` | Deteksi VPN dari aplikasi lain (hanya membaca) |
| `src-tauri/src/trace.rs` | Traceroute ICMP paralel (IcmpSendEcho) |
| `src-tauri/src/watch.rs` | Pemantau server di background + notifikasi |
| `scripts/release.ps1` | Build bertanda tangan + `latest.json` + SHA-256 |
| `src-tauri/src/sys.rs` | Elevasi UAC, buka URL, flush cache DNS |
| `ui/` | Frontend HTML/CSS/JS (tanpa build step) |
| `ui/support.js` | Link Saweria / gambar QRIS. Taruh gambar QRIS di `ui/assets/qris.png` |
| `scripts/make-icon.ps1` | Render ikon sumber |
| `docs/` | Roadmap dan backlog ide |

© 2026 willjon. All rights reserved.

## Lisensi

GPL-3.0, lihat [`LICENSE`](LICENSE). Nama, logo, dan merek pihak ketiga: [`NOTICE.md`](NOTICE.md). Cara berkontribusi: [`CONTRIBUTING.md`](CONTRIBUTING.md); celah keamanan: [`SECURITY.md`](SECURITY.md). Riwayat versi: [`CHANGELOG.md`](CHANGELOG.md).
