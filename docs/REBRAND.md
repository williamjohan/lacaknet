# Rebrand: NetToggle → LacakNet

Status: **selesai 2026-12-04**, kecuali narasi video (menunggu upgrade ElevenLabs ke Starter, lalu `npm run narrate` + `npm run render` di `lacaknet-video`). Centang `[x]` tiap butir yang selesai, supaya sesi berikutnya cukup membaca file ini.

Cara kerja hemat token: satu sesi = satu fase. Buka sesi dengan "lanjut rebrand fase N", baca file ini saja,
kerjakan, centang, lalu commit. Penggantian teks yang mekanis pakai skrip/sed, bukan edit manual per baris.

## Kenapa

- Nama "NetToggle" sudah dipakai aplikasi Android populer (Dhangofa/NetToggle: 92★, F-Droid, sejak Juli 2026)
  dan alat Windows untuk gamer dari 2011 (unquietwiki/NetToggle). Susah dicari dan gampang tertukar.
- "Toggle" hanya berarti nyala/mati. Nilai utama kita adalah **mencari tahu kenapa tidak bisa konek, lalu memperbaikinya**:
  "lacak" pas dengan itu.
- Biayanya paling murah sekarang: belum dipublikasikan ke mana pun, dan satu-satunya pemasang adalah owner.
  Jadi **boleh putus bersih**: tidak perlu migrasi data, redirect, atau kompatibilitas update dari NetToggle.

## Keputusan

**Patokan refactor (disahkan owner 2026-12-04):** artifact identitas brand
https://claude.ai/artifact/2kpPDBJWCwE8denZ8QGTBM, dengan sumber di `assets/brand/` (logo SVG, `design-system/project/README.md`, `tokens.json`).
Semua fase mengikuti itu: nama, penulisan, logo, warna, nada bahasa. Kalau ada yang perlu diubah, ubah sumbernya dulu lalu terbitkan ulang.

| # | Hal | Status |
|---|---|---|
| K1 | Nama: **LacakNet** (satu kata, L dan N kapital). Wordmark: `LACAK` + `NET` dengan NET berwarna cyan, meniru pola `NET`+`TOGGLE` sekarang | ✅ dipilih owner |
| K2 | Domain: `lacaknet.vercel.app` (owner mengatur di GUI Vercel). Domain sendiri bisa menyusul | ✅ |
| K3 | Cek merek di PDKI (pdki-indonesia.dgip.go.id), kelas 9 dan 42 | ⬜ owner |
| K4 | Akun TikTok / IG / YouTube / Discord `@lacaknet` | ⬜ owner |
| K5 | Tagline. Usul: "Lacak kenapa tidak konek, beres sekali klik." / EN: "Find out why it won't connect. Fix it in one click." | ⬜ owner |
| K6 | Logo: konsep baru, warna tetap gradasi cyan → violet (`#22d3ee` → `#8b5cf6`) supaya UI tidak perlu diubah. Usul konsep: kaca pembesar yang lingkarannya berisi jalur/sinyal (lacak + jaringan), menggantikan perisai | ✅ draf A (kaca pembesar + garis ping), 2026-12-04 |
| K7 | **Repo baru, riwayat baru.** Aplikasi + rilis jadi satu repo publik `williamjohan/lacaknet` (kode dan halaman Releases; repo `-releases` terpisah tidak diperlukan lagi). Repo web **di-rename** `nettoggle-web` → `lacaknet-web` (tetap private, commit-nya sudah noreply, Vercel tetap tersambung karena mengenali repo dari ID). Repo lama `net-toggle` dan `net-toggle-releases` dihapus/diarsipkan **setelah** repo baru di-push dan rilis v1.2.0 terverifikasi. Folder lokal cukup di-rename | ✅ |
| K8 | Identifier aplikasi `com.willjon.nettoggle` → `com.willjon.lacaknet` (aman karena belum ada pengguna lain) | ✅ |
| K9 | **Open source**: repo aplikasi `lacaknet` publik. Repo web `lacaknet-web` boleh tetap private (membukanya tidak menambah nilai; secret-nya sudah hanya di env Vercel) | ✅ aplikasi publik · ⬜ web: default private |
| K10 | Lisensi. Usul **GPL-3.0**: siapa pun yang menyebarkan versi modifikasi wajib membuka kodenya juga, jadi tidak ada salinan tertutup yang memakai kerja kita. Alternatif MIT: lebih bebas, termasuk untuk dipakai di produk tertutup | ✅ GPL-3.0 (`GPL-3.0-only`), 2026-12-04 |
| K11 | Riwayat git repo aplikasi: repo publik dimulai dari **satu commit awal** "LacakNet v1.2.0". Alasan: 29 commit lama memakai email Gmail pribadi owner (akan terlihat publik), dan riwayatnya penuh nama lama. Pemindaian 2026-12-04 tidak menemukan secret di riwayat. Riwayat lama disimpan sebagai cadangan `git bundle`, tidak di-push | ✅ |

Sumber kebenaran: folder lokal adalah tempat kerja; repo GitHub baru adalah salinan publik dan cadangan.
Setiap fase diakhiri commit **dan push**, supaya hilangnya PC tidak berarti hilangnya proyek.
Commit memakai email noreply GitHub (`163702289+williamjohan@users.noreply.github.com`), bukan Gmail pribadi.

Aturan bahasa tetap berlaku: jangan menyebut "tembus blokir". Bingkainya *cari tahu kenapa, lalu perbaiki*.

## Fase

### Fase 1 · Identitas visual (repo aplikasi, `assets/brand/`)
- [x] 2–3 draf logo (SVG), owner memilih (K6): `assets/brand/drafts/`
- [x] `assets/brand/lacaknet-mark.svg`, `lacaknet-mark-mono.svg`, `lacaknet-wordmark.svg`, `lacaknet-lockup.svg`
- [x] `scripts/make-icon.ps1` menggambar logo baru → `assets/icon-source.png` → `npx tauri icon assets/icon-source.png`
- [x] Buku brand: `assets/brand/design-system/project/README.md` + `tokens.json` (sumber), diterbitkan sebagai artifact Design System
      https://claude.ai/artifact/2kpPDBJWCwE8denZ8QGTBM (slug `0e375250-55cd-43c3-a625-3284c7dcb5a8`). Ubah di repo dulu, lalu terbitkan ulang
- [x] Simbol `#i-shield` di `ui/index.html` (logo di titlebar dan orb) diganti ikon logo baru

### Fase 2 · Aplikasi (selesai 2026-12-04; `prototype/` dihapus, kunci disalin ke `lacaknet.key`, CHANGELOG dibaca dari repo ini) (repo `net-toggle`, 27 file / 154 baris menyebut nama lama)
- [x] `src-tauri/tauri.conf.json`: `productName`, `mainBinaryName`, `title`, `identifier` (K8), `shortDescription`, `longDescription`, domain di CSP `connect-src`, `plugins.updater.endpoints` (repo rilis baru)
- [x] `src-tauri/Cargo.toml`: `name = "lacaknet"`, `description` (lalu `Cargo.lock` ikut ter-update saat build)
- [x] `src-tauri/src/main.rs`: menu tray "Buka LacakNet", tooltip, notifikasi "LacakNet tetap memantau", log helper `lacaknet-helper.log`, pesan `expect`
- [x] `src-tauri/src/log.rs`: folder `%LOCALAPPDATA%\LacakNet\logs`, `lacaknet.log` / `lacaknet.old.log`, judul laporan crash/diagnostik
- [x] `src-tauri/src/dns.rs`: `APP_KEY` → `SOFTWARE\LacakNet`
- [x] `src-tauri/src/diag.rs`: User-Agent `LacakNet/1.0` (2 tempat)
- [x] `src-tauri/src/trace.rs`: payload **harus tetap 16 byte**: `b"LacakNet-trace!!"`
- [x] Komentar di `vpn.rs`, `dns.rs`, `main.rs`
- [x] `src-tauri/windows/hooks.nsh`: `LacakNet.exe --restore-dns`
- [x] `ui/index.html`: `<title>`, wordmark `LACAK<span>NET</span>`, versi footer
- [x] `ui/i18n.js`: 22 string (id + en), termasuk `report.title`, `support.*`, `help.*`
- [x] `ui/app.js`: `SITE` → domain baru; `CODE_RE` → domain baru + awalan kode berbagi `NT1.` → `LN1.`
      (cukup menerima `LN1.`; kode lama tidak perlu didukung); teks mock diagnostik
- [x] `scripts/release.ps1` dan `publish.ps1`: `$repo`, nama file `LacakNet_${ver}_x64-setup.exe` / `-update.exe`, judul rilis, pesan.
      Kunci tanda tangan boleh tetap; ganti nama file kunci ke `lacaknet.key` dan sesuaikan `docs/RELEASE.md`
- [x] `README.md`, `docs/RELEASE.md`, `ROADMAP.md`, `IDEAS.md`, `VIDEO.md`
- [x] `prototype/powershell/`: sudah tidak dipakai sejak versi Rust. Usul: hapus (tetap ada di riwayat git), bukan di-rebrand
- [x] `cargo build` + `npx tauri build` lolos; jalankan dan cek titlebar, tray, notifikasi, laporan, log
      (2026-12-04: build, `cargo test`, CLI `--diagnostics`/`--trace` lolos; cek visual di jendela/tray/notifikasi **belum**, owner)

### Fase 3 · Repo publik + rilis pertama LacakNet (v1.2.0)
- [x] Cadangan riwayat lama: `git bundle create ..\backup\net-toggle-history.bundle --all` (juga untuk repo rilis)
- [x] Rename folder lokal: `net-toggle` → `lacaknet`, `nettoggle-web` → `lacaknet-web`, `nettoggle-video` → `lacaknet-video`
- [x] `lacaknet`: hapus `.git`, `git init`, set email noreply, satu commit awal; buat repo publik `williamjohan/lacaknet` (`gh repo create --public`) dan push
- [x] Tambah `LICENSE` (K10), `NOTICE.md` (asal-usul ikon/logo, font sistem Windows, Cloudflare/WARP sebagai merek pihak ketiga), `CONTRIBUTING.md` singkat,
      `SECURITY.md` (cara melapor celah keamanan), lencana di README (rilis, jumlah download, lisensi)
- [x] Hook pre-commit penolak secret (sudah ada di repo web) dipasang juga di `lacaknet`
- [x] `CHANGELOG.md` dipindah dari repo rilis ke `lacaknet`; riwayat v1.0–v1.1.1 tetap dicatat dengan keterangan "sebelumnya NetToggle"
- [x] `release.ps1` / `publish.ps1` / updater `endpoints`: repo `williamjohan/lacaknet` (rilis di repo yang sama)
- [x] Ikuti `docs/RELEASE.md`: build → draft → uji → owner bilang "publish"
- [x] PC owner: **uninstall NetToggle dulu** (uninstaller memulihkan DNS lewat `--restore-dns`), lalu pasang LacakNet.
      Hapus sisa `%LOCALAPPDATA%\NetToggle`, `HKCU\SOFTWARE\NetToggle`, dan `%USERPROFILE%\.tauri\nettoggle.key` (setelah kunci dipindah)
- [x] Setelah LacakNet v1.2.0 terpasang dan pengecekan update-nya terverifikasi: hapus repo lama `net-toggle` dan `net-toggle-releases`
      (owner, di GitHub). Menghapus repo tidak bisa dibatalkan, jadi lakukan paling akhir

### Fase 4 · Website (live 2026-12-04, setelah v1.2.0 dipublikasikan; sisa: hapus domain lama + Google Sheet, owner) (repo `nettoggle-web`, 16 file / 85 baris)
- [x] Rename repo GitHub: `gh repo rename lacaknet-web -R williamjohan/nettoggle-web`, lalu `git remote set-url origin` di folder lokal
- [x] Vercel (owner, di GUI):
      - Settings → General: ganti nama proyek → `lacaknet-web`
      - Settings → Domains: tambahkan `lacaknet.vercel.app`. Mengganti nama proyek **tidak** otomatis mengganti domain lama; hapus `nettoggle-web.vercel.app` setelah domain baru jalan
      - Settings → Git: cek sudah menunjuk `lacaknet-web` (seharusnya otomatis setelah rename)
      - Env vars (`FEEDBACK_*`, dll.) tetap; cek `NEXT_PUBLIC_SITE_URL` kalau pernah di-set
- [x] `src/app/[lang]/dictionaries/id.ts` dan `en.ts` (63 string): baca ulang copy-nya sekalian, jangan hanya ganti kata
- [x] `src/lib/site.ts` (`RELEASES_REPO`), `src/lib/release.ts` (User-Agent), `src/app/download/route.ts` (nama file installer)
- [x] `src/app/[lang]/layout.tsx` (metadata), `page.tsx`, `feedback/page.tsx`, `s/[code]/page.tsx` (awalan `LN1.`), `opengraph-image.tsx`
- [x] `src/app/api/feedback/route.ts`: daftar origin yang diizinkan (domain baru + origin aplikasi Tauri), komentar
- [x] `src/app/icon.png`, `public/icon.png` dari logo baru; `public/screens/` diambil ulang dari aplikasi yang sudah di-rebrand (setelah Fase 2)
- [x] `public/feed.json`, `next.config.ts` (komentar), `globals.css` (komentar), `README.md`, `package.json`
- [x] Google Apps Script / Google Sheet masukan: ganti nama sheet/proyek kalau ada label "NetToggle" (owner, di Google)
- [x] Deploy lalu cek: halaman id/en, `/download`, `/feedback`, halaman berbagi `/s/...`, gambar OG, form masukan dari aplikasi

### Fase 5 · Video (repo `nettoggle-video` → `lacaknet-video`, 9 file / 19 baris)
- [x] `src/app.css`: salin ulang dari `ui/style.css` yang baru
- [x] `src/ui/AppWindow.tsx` (wordmark), `src/ui/Icons.tsx` (ikon logo), `src/scenes/common.tsx` (`BigLogo`, `SITE`), `Publik.tsx`
- [~] `narration.json`: 5 baris menyebut nama. Tulis **"Lacak Net"** (dua kata) supaya TTS membacanya benar; uji 1 baris dulu.
      Buat ulang hanya baris yang berubah: hapus mp3-nya, lalu `npm run narrate`
- [x] Teks di layar (`GAMER_CAPTIONS` / `PUBLIK_CAPTIONS`) dan `docs/VIDEO.md`
- [x] Render ulang: `npm run render` (versi tanpa suara, 2026-12-04)

### Fase 6 · Bersih-bersih
- [x] Deskripsi dan topik repo GitHub, halaman Saweria (kalau menyebut nama)
- [x] Memori Claude (`net-toggle-status`) diperbarui
- [x] Cek akhir di semua repo: `git grep -i -n -E "net.?toggle|NT1\."` → hanya tersisa di catatan riwayat (CHANGELOG, file ini)

## Setelah rebrand (dari pengamatan Dhangofa/NetToggle, masuk ROADMAP)

- **winget** (lalu Scoop / Microsoft Store): jalur install yang lebih dipercaya daripada .exe dari web
- **Jaga DNS**: pasang ulang Secure DNS otomatis kalau diubah oleh router, VPN, atau update Windows
- README dan web dengan lencana jumlah download + galeri screenshot
- CLI untuk admin server: `lacaknet scan host:port`, `lacaknet dns cloudflare`
- Menu tray untuk scan server favorit
