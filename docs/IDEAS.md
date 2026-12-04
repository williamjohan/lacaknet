# Backlog ide, edge case & catatan bisnis

Disusun ulang 2026-12-04 (setelah v1.2.1). Semua ide yang sebelumnya tersebar di file ini, `ROADMAP.md`, `REBRAND.md`
dan feed "Segera hadir" di web dikumpulkan di sini, lalu diberi label kesulitan dan dampak.

## Cara membaca

**Kesulitan**
- 🟢 **Mudah**: cukup satu sesi kerja, tanpa biaya atau infrastruktur baru.
- 🟡 **Sedang**: 2–3 sesi, atau butuh pendaftaran/akun pihak ketiga.
- 🔴 **Sulit / ribet**: butuh server sendiri, biaya rutin, riset, atau risiko hukum/teknis yang harus dipikirkan dulu.

**Dampak** (ke jumlah pengguna, kepercayaan, atau nilai unik LacakNet)
- ⭐⭐⭐ **Tinggi**: langsung terasa oleh banyak orang, atau membuka jalur pertumbuhan baru.
- ⭐⭐ **Sedang**: membantu sebagian pengguna, atau memperbaiki akurasi.
- ⭐ **Rendah**: rapi-rapi, kasus pinggiran.

## Peta cepat

| | Dampak tinggi ⭐⭐⭐ | Dampak sedang/rendah |
|---|---|---|
| **Mudah / sedang** | **Kerjakan dulu (quick win):** A1–A8 | **Isi waktu luang:** C1–C9 |
| **Sulit** | **Proyek besar, rencanakan:** B1–B5 | **Tunda:** D1–D3 |

## A · Quick win (mudah–sedang, dampak tinggi)

| # | Ide | Kesulitan | Dampak | Kenapa penting | Langkah awal |
|---|---|---|---|---|---|
| A1 | **Bagikan hasil scan sebagai link** (`/r/<kode>` di web: kesimpulan, DNS sekarang vs bersih, rute) | 🟡 | ⭐⭐⭐ | Pengguna bisa kirim bukti ke admin server, CS provider, atau grup. Setiap link = iklan gratis LacakNet | Pola sama dengan `/s/` (daftar server); kode diringkas, tanpa data pribadi |
| A2 | **Jaga DNS**: pasang ulang Secure DNS otomatis kalau diubah router, VPN, atau update Windows | 🟡 | ⭐⭐⭐ | Keluhan umum "DNS balik sendiri". Bikin LacakNet tetap berguna setelah klik pertama | Cek berkala di watcher yang sudah ada; notifikasi saat dipulihkan; bisa dimatikan |
| A3 | **Ping ke beberapa region** (Jakarta, Singapura, Tokyo, Hong Kong, dll.) sekaligus | 🟡 | ⭐⭐⭐ | Gamer ingin tahu region server mana yang paling enak. Sudah dijanjikan di "Segera hadir" | TCP connect ke endpoint publik per region (seperti monitor ping 30 dtk), tampil sebagai daftar berurut |
| A4 | **Panduan per game** di web (`/id/game/ragnarok`, `/mu-online`, `minecraft`, …): masalah umum + cara cek pakai LacakNet | 🟢 per halaman | ⭐⭐⭐ | Jalur Google paling kuat ("ragnarok private server login timeout"). Konten, bukan kode | Mulai 3 game terbesar di komunitasmu; template satu halaman |
| A5 | **Laporkan false positive antivirus** (MaxSecure, Trapmine, Microsoft WDSI) lalu Reanalyze di VirusTotal | 🟢 (owner) | ⭐⭐⭐ | Satu deteksi merah di VirusTotal cukup bikin orang batal pasang | Formulir di situs masing-masing vendor, lampirkan SHA-256 dari halaman Download |
| A6 | **Code signing gratis lewat SignPath Foundation** (untuk proyek open source) | 🟡 | ⭐⭐⭐ | Menghilangkan peringatan SmartScreen "Windows protected your PC". Sekarang memungkinkan karena repo publik sudah bersih | Butuh CI (C1) dulu; daftar di signpath.org/foundation |
| A7 | **winget** (`winget install LacakNet`), lalu Scoop | 🟡 | ⭐⭐ ~ ⭐⭐⭐ | Jalur install yang dipercaya orang teknis dan admin; muncul di pencarian winget | Manifest ke `microsoft/winget-pkgs`; idealnya setelah A6 supaya lolos validasi lebih mulus |
| A8 | **Narasi video Publik** (7 baris di ElevenLabs web, seperti video Gamer) | 🟢 | ⭐⭐ ~ ⭐⭐⭐ | Video kedua untuk audiens umum (situs diblokir), cocok untuk Reels/FB | Rekam 7 baris di `NASKAH.md` bagian B, taruh di `voice-samples/suara-saya/publik/` |

## B · Proyek besar (sulit, dampak tinggi)

| # | Ide | Kesulitan | Dampak | Kenapa penting | Yang harus dipikirkan dulu |
|---|---|---|---|---|---|
| B1 | **Bot Discord** `/lacak host:port`: cek server langsung dari grup komunitas | 🔴 | ⭐⭐⭐ | Gebrakan: LacakNet hadir di tempat komunitas berkumpul. Admin pasang sekali, ribuan member melihatnya | Hosting (Discord interactions bisa di serverless Vercel); rate limit supaya tidak dipakai untuk spam/scan massal |
| B2 | **Cek dari luar negeri**: server mencoba target dari luar Indonesia untuk membedakan "server mati" vs "jalur diblokir/dikunci negara" | 🔴 | ⭐⭐⭐ | Nilai unik yang tidak dimiliki aplikasi lain. Sudah di "Segera hadir" | Probe dari fungsi serverless di region luar (TCP/TLS saja); batas per IP; hanya port yang wajar |
| B3 | **Widget pengecek untuk admin server game** (B2B): tempel di launcher atau situs server | 🔴 | ⭐⭐⭐ | Pemain langsung tahu masalahnya di pihak mana; admin berkurang tiket "kok gak bisa login" | Mulai dari halaman web khusus per server (`/cek/<server>`) sebelum widget; cari 1–2 admin untuk uji coba |
| B4 | **Optimasi rute untuk game** (relay seperti ExitLag/GearUP) | 🔴🔴 | ⭐⭐⭐ | Satu-satunya jalur berbayar yang jelas | Biaya server relay, latensi, dan posisi hukum. Pasarkan sebagai "rute lebih stabil", **bukan** "tembus blokir" |
| B5 | **Domain sendiri** (mis. `lacaknet.id` / `.app`) + email kontak | 🟢 teknis, 💰 biaya | ⭐⭐ ~ ⭐⭐⭐ | Lebih dipercaya daripada `*.vercel.app`; sekaligus amankan nama | Cek ketersediaan; arahkan ke Vercel; link lama tetap jalan (redirect) |

## C · Isi waktu luang (mudah–sedang, dampak sedang/rendah)

| # | Ide | Kesulitan | Dampak | Catatan |
|---|---|---|---|---|
| C1 | CI GitHub Actions: build + test + artefak installer | 🟡 | ⭐⭐ | Syarat A6; rilis tidak lagi bergantung pada PC owner |
| C2 | Riwayat scan + ekspor laporan (PDF/teks) | 🟡 | ⭐⭐ | Melengkapi A1 untuk komplain ke provider; sudah di "Segera hadir" |
| C3 | Scan server favorit dari menu tray | 🟢 | ⭐⭐ | Satu klik tanpa membuka jendela |
| C4 | Peringatan ringan di jaringan kantor/kampus (DNS privat yang memfilter, mis. Fortinet) | 🟢 | ⭐⭐ | Etika & keamanan pengguna; lihat edge case |
| C5 | Resolver bersih cadangan (DoH Quad9/AdGuard) + label "kurang pasti" kalau semua DoH diblokir | 🟢 | ⭐⭐ | Akurasi dokter koneksi |
| C6 | Deep link `lacaknet://` dari halaman web `/s/…` ("Buka di aplikasi") | 🟡 | ⭐⭐ | Discord/WhatsApp tidak bisa klik custom scheme, jadi lewat halaman web |
| C7 | Kesimpulan lebih spesifik saat tes port gagal di dua IP berbeda (CDN) | 🟢 | ⭐ | Edge case |
| C8 | Tandai hasil benchmark DNS yang mencurigakan (<3 ms atau IP beda dari DoH) | 🟢 | ⭐ | Edge case: UDP 53 dibajak transparan |
| C9 | UI menampilkan semua adapter aktif, bukan hanya yang pertama | 🟡 | ⭐ | Edge case multi-adapter |

## D · Tunda

| # | Ide | Kesulitan | Dampak | Alasan ditunda |
|---|---|---|---|---|
| D1 | Versi Mac / Android | 🔴 | ⭐⭐ | Kode DNS/WARP sangat khusus Windows; pasar utama komunitas game PC |
| D2 | Microsoft Store | 🟡 | ⭐ | Butuh akun developer berbayar dan paket MSIX; winget (A7) lebih murah dulu |
| D3 | CLI publik untuk admin (`lacaknet scan host:port`) | 🟢 | ⭐ | Sudah ada sebagai flag debug (`--diagnose`, `--trace`); baru berguna kalau B3 jalan |

## Usulan urutan

1. **Berikutnya (v1.3):** A1 bagikan hasil scan, A3 ping multi-region, C3 scan dari tray. Ketiganya fitur yang langsung terasa dan cocok untuk "Yang baru".
2. **Sambil jalan (owner, non-kode):** A5 false positive, A8 narasi video Publik, A4 panduan 3 game pertama.
3. **Kepercayaan (v1.4):** C1 CI → A6 code signing → A7 winget, lalu A2 Jaga DNS.
4. **Gebrakan:** B1 bot Discord atau B2 cek dari luar negeri. Pilih satu, uji di 1–2 komunitas dulu.

Setiap fitur yang dirilis: isi "Yang baru" (aplikasi + web) dan pindahkan dari "Segera hadir" (`lacaknet-web/public/feed.json`).

## Tugas owner yang masih terbuka (non-kode)

- Uji deteksi VPN dengan VPN sungguhan (Proton VPN gratis)
- Uji enkripsi DNS: nyalakan Secure DNS Cloudflare, buka https://1.1.1.1/help → "Using DNS over HTTPS (DoH)" harus Yes
- Uji toggle Secure DNS / WARP dari menu tray
- Uji kirim masukan dari aplikasi, cek baris baru di Google Sheet
- K3 cek merek di PDKI, K4 akun `@lacaknet`, K5 tagline final (lihat `REBRAND.md`)

## Edge case yang ditemukan (belum ditangani)

- **Jaringan kantor/kampus.** Mengganti DNS bisa melanggar kebijakan tempat tersebut. Tampilkan peringatan ringan kalau DNS jaringan adalah IP privat yang memfilter (misalnya terdeteksi Fortinet). → C4
- **Enkripsi DNS Windows 11 dengan `udpfallback=yes`.** Kalau DoH ke provider diblokir, Windows kembali ke DNS biasa supaya internet tidak putus; dokter koneksi tetap mendeteksi kalau jawabannya dipalsukan.
- **DoH diblokir.** Kalau 1.1.1.1:443 dan 8.8.8.8:443 diblokir, resolver bersih jatuh ke UDP 53 yang bisa dibajak transparan. → C5
- **Multi-adapter.** DNS diterapkan ke semua adapter Ethernet/Wi-Fi aktif yang punya gateway, tapi UI hanya menampilkan adapter pertama. → C9
- **Uninstall + UAC.** Pengembalian DNS saat uninstall memunculkan UAC; kalau dibatalkan, DNS tetap di provider (uninstall tetap jalan).
- **Port login server game beragam.** Port login tiap server harus dari admin komunitasnya (alasan Server Saya diisi pengguna, bukan preset bawaan).
- **Tes port beda IP.** Kalau DNS sistem dan bersih memberi IP berbeda (CDN) dan keduanya gagal, kesimpulannya masih generik. → C7
- **Benchmark DNS lewat UDP 53.** Kalau ISP membajak UDP 53 secara transparan, angka benchmark mengukur resolver ISP. → C8
- **Ping monitor = waktu connect TCP**, bukan ICMP atau ping in-game (UDP). Mendekati ping nyata, tapi game berbasis UDP bisa berbeda.
- **Traceroute ICMP.** Banyak router/server membuang ICMP, jadi "tidak menjawab" di akhir rute belum tentu putus; ringkasan sudah menyebut ini.
- **Notifikasi Windows** tampil atas nama aplikasi terpasang; saat `npm run dev` bisa tampil sebagai PowerShell.
- **Kunci update** (`%USERPROFILE%\.tauri\lacaknet.key`) wajib dibackup. Hilang = semua pengguna harus install ulang manual.

## Catatan bisnis (2026-12-03, diperbarui 2026-12-04)

- Strategi owner: sebar gratis lewat komunitas, donasi sukarela via Saweria/QRIS. Dukungan Saweria pertama masuk 2026-12-04.
- Nilai unik = diagnosis "kenapa tidak bisa konek + cara memperbaikinya", bukan toggle DNS (banyak alternatif gratis).
- Hindari memasarkan sebagai alat "tembus blokir": posisi hukumnya abu-abu (Komdigi/UU ITE).
- Arah pengembangan berbayar yang mungkin: optimasi rute gamer (B4, butuh server relay), atau B2B ke pengelola komunitas/server (B3).
- Arahkan pengunjung ke situs sendiri (lacaknet.vercel.app), bukan ke repo kode: unduhan lewat `/download`, catatan versi di `/baru`.
