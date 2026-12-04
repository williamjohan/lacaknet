# Roadmap

> Catatan apa yang sudah dikerjakan per versi. Ide berikutnya, lengkap dengan label kesulitan dan dampak: `docs/IDEAS.md`.

## v1.0.0 — Rust rewrite (2026-12-03)

- [x] Migrasi prototipe PowerShell ke Rust + Tauri 2
- [x] Secure DNS dengan 4 provider (Cloudflare, Google, Quad9, AdGuard) + kembali ke Auto
- [x] DNS IPv6 ikut diatur (cegah kebocoran DNS lewat IPv6)
- [x] Elevasi UAC hanya saat mengubah DNS (helper `--apply-dns`)
- [x] Toggle Cloudflare WARP + tombol install
- [x] Target scan: DNS sistem vs DoH, probe TLS asli, latensi, tombol perbaikan
- [x] Deteksi sertifikat bermasalah / SSL inspection (IP sama, TLS gagal)
- [x] UI baru: orb status, chip provider, panel hasil, riwayat target
- [x] Tombol donasi (Saweria/QRIS) yang bisa dikonfigurasi
- [x] Installer NSIS per-user, WebView2 bootstrapper ter-embed (Win10/11)
- [x] Link Saweria diisi (`ui/support.js`)
- [x] Gambar QRIS langsung (`ui/assets/qris.png`, hanya kode QR tanpa nama)
- [x] Tes port TCP untuk server game (`host:port`)
- [x] Salin laporan hasil scan (untuk grup komunitas / admin server)
- [x] Tes kecepatan DNS + tanda provider tercepat
- [x] Uninstall mengembalikan DNS ke Auto (bukan saat update)
- [x] Netral untuk semua komunitas game (tanpa default Ragnarok), author `willjon`
- [x] Server Saya: simpan server bernama + cek semua sekali klik
- [x] Uji manual oleh owner: toggle DNS (UAC), toggle WARP, install/uninstall

## v1.1 — Distribusi komunitas

Wajib sebelum rilis publik:
- [x] Repo rilis publik (sejak rebrand: satu repo publik `williamjohan/lacaknet` untuk kode + rilis, commit memakai email noreply GitHub)
- [x] Landing page: download, screenshot, FAQ SmartScreen, hash SHA-256 + link VirusTotal, donasi (ID/EN)
- [x] Rilis v1.0.0 dipublikasikan 2026-12-03 (dibuat ulang dengan deteksi VPN + aset `_update.exe`); download langsung lewat https://lacaknet.vercel.app/download
- [x] Upload installer ke VirusTotal (2026-12-03): 2 deteksi generik/ML (MaxSecure `susgen`, Trapmine `ml.score`) = false positive; FAQ antivirus ditambahkan di web
- [ ] Owner melaporkan false positive ke MaxSecure, Trapmine, dan Microsoft (WDSI), lalu Reanalyze di VirusTotal
- [x] Percayai CA Windows saat probe (`rustls-platform-verifier`), supaya pengguna kantor/kampus tidak mendapat "sertifikat bermasalah" palsu
- [x] Auto-update (Tauri updater + kunci tanda tangan; `scripts/release.ps1` membuat `latest.json`). Aktif setelah repo rilis publik ada
- [x] Ikon tray (buka/keluar; jendela bersembunyi di tray saat ada server dipantau) + single instance
- [x] Toggle Secure DNS/WARP dari menu tray (centang + tooltip status; jalur yang sama dengan tombol di jendela)
- [x] Bahasa Inggris (i18n ID/EN, termasuk teks dari backend, menu tray, notifikasi)
- [x] Tema terang & gelap (ikut sistem sampai dipilih manual)
- [x] Cek update berkala (tiap 6 jam) + `release.ps1 -Version X.Y.Z` menaikkan versi di 3 file
- [x] Deteksi adapter baru setelah Secure DNS menyala + tombol "Terapkan"
- [x] Registrasi WARP otomatis saat pertama kali connect
- [x] Pengaman credential: `.gitignore` file rahasia + pre-commit hook `.githooks/pre-commit`
- [x] Review UI/UX: focus ring keyboard, area klik 28px+, efek tekan, angka tabular, reduced motion, Esc/Ctrl+K, empty state Server Saya
- [x] Tombol "?" di kartu DNS/WARP: penjelasan DNS vs WARP vs VPN + urutan mencoba
- [x] Link berbagi server lewat web: tombol Bagikan menyalin `https://lacaknet.vercel.app/s/<kode>`; halaman web menampilkan daftar + langkah; link atau kode bisa ditempel di kolom scan
- [ ] (opsional) Deep link `lacaknet://` supaya link web bisa langsung membuka aplikasi

Usulan fitur (2026-12-03):
- [x] Monitor ping server game: grafik ping 30 detik, jitter, koneksi gagal (%)
- [x] Bagikan/impor daftar Server Saya lewat kode teks (admin komunitas membagikan satu kode)
- [x] "Kabari kalau online": pantau server saat maintenance, notifikasi Windows saat kembali online
- [x] Cek rute (traceroute ringkas): putusnya di ISP, di tengah jalan, atau di server

## v1.2 — Kepercayaan & kualitas

- [ ] Sertifikat code signing. Keputusan 2026-12-03: ditunda. Putuskan saat CI: open source (SignPath Foundation, perlu repo publik bersih tanpa riwayat lama) atau layanan signing berbayar
- [x] Log crash & error lokal (`%LOCALAPPDATA%\LacakNet\logs`): panic hook + error backend/UI; dialog laporan otomatis setelah crash; "Salin info diagnostik"; CLI `--diagnostics`. Tidak ada yang dikirim otomatis
- [ ] CI GitHub Actions: build + test + artefak installer

## Deteksi VPN (keputusan 2026-12-03: LacakNet tidak mengontrol VPN)

Pengguna menyambungkan VPN dari aplikasi penyedianya sendiri; LacakNet hanya mendeteksi dan menjelaskan.
- [x] Deteksi VPN dari aplikasi lain (Proton, NordVPN, Mullvad, Surfshark, WireGuard, OpenVPN, VPN kantor, VPN bawaan Windows) + apakah semua trafik benar-benar lewat VPN
- [x] "Terlihat dari {negara}" saat WARP/VPN aktif (Cloudflare trace), di status, hasil scan, dan laporan
- [x] Scan ulang otomatis saat VPN berubah
- [x] Saran informatif bila hasil gagal tanpa tombol perbaikan (server mungkin membatasi negara)
- [x] Tombol "?" di setiap fitur: status, DNS, WARP, scan, alat setelah scan, Server Saya
- [ ] Uji dengan VPN sungguhan (Proton VPN gratis) oleh owner
- [ ] (nanti) "Cek dari luar negeri" lewat web, untuk membedakan server mati vs jalur yang diblokir/dikunci negara
- [-] Dibatalkan: impor/kontrol WireGuard, VPN gratis bawaan, wizard VPS

## Sneak peek & masukan (feed dari web)

- [x] `lacaknet-web/public/feed.json` (schema 1): daftar sneak peek (status idea/exploring/building/soon, teks ID/EN) + `links.feedback`. Aplikasi membacanya tiap start & 6 jam, divalidasi ketat, disimpan sebagai cache; CSP hanya mengizinkan domain web
- [x] Footer aplikasi: "Segera hadir" (sneak peek) + "Masukan"
- [x] Formulir masukan di dalam aplikasi (jenis, pesan, kontak opsional, info diagnostik yang bisa dilihat dulu) dan di web `/feedback`. Keduanya mengirim ke `lacaknet-web/api/feedback` → Google Apps Script → Google Sheet owner (+ email). URL & secret Apps Script hanya di env Vercel (`FEEDBACK_SHEET_URL`, `FEEDBACK_SECRET`); filter bot: honeypot, batas per IP, cek origin

## Tech debt owner (non-kode)

- [ ] Laporkan false positive ke MaxSecure, Trapmine, dan Microsoft (WDSI), lalu Reanalyze di VirusTotal
- [ ] Uji deteksi VPN dengan VPN sungguhan (Proton VPN gratis)
- [ ] Uji enkripsi DNS: nyalakan Secure DNS Cloudflare (atau klik "Aktifkan"), lalu buka https://1.1.1.1/help → "Using DNS over HTTPS (DoH)" harus Yes
- [ ] Uji toggle Secure DNS / WARP dari menu tray
- [x] Buat Google Sheet + Apps Script masukan dan isi env Vercel (2026-12-04)
- [ ] Uji kirim masukan dari aplikasi & web, cek baris baru di Sheet + email
- [ ] Uji installer v1.1.0 sebelum dipublikasikan

## Temuan audit 2026-12-03

- [x] Secure DNS di Windows 11 sekaligus mengaktifkan DNS-over-HTTPS bawaan Windows (`netsh dns ... autoupgrade=yes udpfallback=yes`); status "terenkripsi" + tombol Aktifkan untuk pengguna lama
- [x] Auto-update memakai aset `_update.exe` terpisah (`release.ps1`)

## Web promosi (Next.js + TypeScript, Vercel)

- [x] Repo `lacaknet-web` (private, github.com/williamjohan/lacaknet-web), halaman statis `/id` + `/en`, info rilis diambil di server, gambar preview OG, sitemap
- [x] Hero berbasis masalah + bagian "Pilih masalahmu" (6 keluhan → fitur yang menyelesaikannya)
- [x] Live di https://lacaknet.vercel.app (hook umum, bagian "Bedanya dengan aplikasi VPN biasa", jumlah unduhan dari GitHub, Vercel Analytics)
- [ ] Aktifkan Analytics di dashboard Vercel; isi `NEXT_PUBLIC_SITE_URL` bila punya domain
- [x] Hubungkan repo ke Vercel (owner login)
- [x] Download langsung lewat `/download` (redirect ke aset installer, tanpa halaman GitHub)
- [ ] Link berbagi server `/s/NT1…` dengan preview Discord/WhatsApp
- [ ] Panduan per game untuk SEO
- [x] GitHub Pages lama dihapus (2026-12-03); repo rilis hanya berisi installer + catatan rilis
- [x] Link berbagi server `/s/<kode>` (noindex) + perbaikan matcher proxy (dulu hanya `/` yang diarahkan ke bahasa)
