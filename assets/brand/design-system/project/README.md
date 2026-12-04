# LacakNet

**Lacak kenapa tidak konek, beres sekali klik.**

LacakNet adalah aplikasi Windows gratis. Ia mencari tahu kenapa situs, aplikasi, atau server game tidak bisa dijangkau dari jaringanmu,
lalu menawarkan perbaikan sekali klik: Secure DNS atau Cloudflare WARP. Sasaran utamanya orang Indonesia: pemain game (terutama
private server) dan pengguna awam yang tiba-tiba tidak bisa membuka situs. Dulu bernama NetToggle; nama itu tidak dipakai lagi.

Sumber token di sistem ini adalah `ui/style.css` di repo aplikasi. Kalau keduanya berbeda, file CSS itu yang benar.

## Nama

| Konteks | Tulis | Contoh |
|---|---|---|
| Dalam kalimat | **LacakNet** (satu kata, L dan N kapital) | "Buka LacakNet, ketik alamat servernya." |
| Logo, titlebar, wordmark | **LACAKNET**, dengan `NET` berwarna `accent` | titlebar aplikasi, sampul video |
| Narasi suara (TTS) | "Lacak Net" | supaya dibaca dua kata |
| Kode, file, domain | `lacaknet` | `lacaknet.vercel.app`, `LacakNet_1.2.0_x64-setup.exe` |

Jangan menulis: Lacaknet, Lacak-Net, LACAK NET (dengan spasi), atau LN sebagai singkatan di hadapan pengguna.

## Nada bahasa

- Santai, jelas, pendek. Bahasa Indonesia sehari-hari ("kamu", bukan "Anda"); istilah teknis boleh, asal langsung dijelaskan.
- Bingkainya selalu: **cari tahu kenapa, lalu perbaiki**. Jangan pernah menulis "tembus blokir", "bypass", atau janji membuka situs terlarang.
- Hasil scan menyebut fakta dulu, lalu saran: "DNS jaringan memberi alamat palsu. Ganti ke Secure DNS untuk membukanya."
- Angka di naskah suara ditulis sebagai kata ("tiga puluh delapan milidetik"); di layar sebagai angka ("38 ms").
- Hindari: tanda seru beruntun, huruf kapital untuk teriak, emoji di UI (boleh di laporan yang disalin ke grup).

## Logo

Grup **Logos**:
- `lacaknet-mark.svg`: tile gradasi + kaca pembesar berisi garis ping. Logo utama, ikon aplikasi, favicon.
- `lacaknet-mark-mono.svg`: kaca pembesar saja, satu warna (`currentColor`), untuk tray monokrom, cetak, atau latar berwarna.
- `lacaknet-wordmark.svg`: wordmark.
- `lacaknet-lockup.svg`: tile + wordmark.

Arti: kaca pembesar = *melacak*, garis ping = *koneksi*. Garis ping juga merujuk fitur ping 30 detik.

Aturan:
- Gradasi tile selalu `brand-cyan` → `brand-violet` pada 135° (kiri-atas ke kanan-bawah), sama di tema gelap dan terang. Jangan diganti warna lain.
- Glyph selalu putih (`on-accent`) di atas tile. Di luar tile, pakai versi mono.
- Ruang kosong di sekeliling logo minimal ¼ lebar tile.
- Ukuran terkecil 16 px (tray). Di bawah 24 px garis ping mulai samar; itu wajar, bentuk kaca pembesarnya tetap terbaca.
- Sudut tile 220/1024 (≈21.5%) dari sisi. Jangan dibuat lingkaran atau kotak tajam.
- Jangan memberi bayangan, garis tepi, atau efek 3D. Cahaya (`glow-accent`) hanya di tema gelap.
- Wordmark memakai Bahnschrift (font bawaan Windows). Untuk materi cetak atau web di luar Windows, pakai versi yang teksnya sudah dikonversi ke path (belum dibuat: lihat "Belum ada").

## Warna

Tema gelap adalah tema utama dan bawaan aplikasi; tema terang tersedia.

- **Brand**: `brand-cyan` dan `brand-violet` hanya sebagai pasangan gradasi (logo, tombol utama, toggle aktif). Jangan dipakai sebagai warna latar besar.
- **Permukaan**: latar jendela adalah gradasi `surface-raised` → `surface` dengan dua cahaya lembut (cyan kanan-atas, violet kiri-bawah) dan grid tipis. Kartu memakai `glass` dengan tepi `line`.
- **Teks**: `ink` untuk isi, `ink-soft` untuk penjelasan, `ink-muted` untuk label. `accent` untuk link dan kata kunci.
- **Status**: `ok` / `warn` / `bad` hanya berarti status hasil (berhasil / perlu tindakan / gagal), selalu bersama label teks, tidak pernah warna saja.
- **WARP**: `accent-violet`; **Secure DNS**: `accent`. Konsisten di ikon, tile, dan orb.
- Kontras: semua pasangan teks di atas lolos 4.5:1 di tema gelap. Di tema terang, `accent` dan `ok` hanya untuk teks tebal/besar (lihat catatan token).

## Tipografi

Tiga keluarga, semuanya font bawaan Windows (tidak ada file font yang dikirim):
- **display** (Bahnschrift): wordmark, judul, tombol, eyebrow huruf kapital berjarak.
- **body** (Segoe UI Variable): teks biasa.
- **mono** (Cascadia Mono): alamat, IP, port, kode status (`TERHUBUNG`, `TIMEOUT`), dengan angka tabular.

Tombol dan eyebrow huruf kapital dengan jarak huruf (`button` 0.08em, `eyebrow` 0.16em). Selain itu huruf biasa.

## Bentuk dan ikon

- Sudut membulat besar: kartu `radius-lg`, tombol/input `radius-md`, jendela `radius-xl`.
- Ikon UI: garis 1.8, ujung bulat, grid 24, `currentColor`, tanpa isi. Ikon di dalam tile berwarna (cyan untuk DNS, violet untuk WARP, pink untuk dukungan).
- Gerak: halus dan cepat (0.15–0.3 dtk, kurva `cubic-bezier(.2,.8,.2,1)`). Orb status berputar hanya saat perlindungan aktif. Hormati "kurangi gerakan".

## Di mana brand ini dipakai

Aplikasi Windows (Tauri, `ui/`), website `lacaknet.vercel.app` (Next.js), dan video promosi (Remotion). Ketiganya memakai token yang sama.

## Belum ada

- Wordmark dengan teks dikonversi ke path (untuk dipakai di luar Windows).
- Komponen (tombol, kartu, hasil scan) sebagai pustaka; sekarang komponen hanya ada di `ui/` aplikasi dan disalin ke video.
- Ikon aplikasi `.ico`/`.png` akan dibuat dari `lacaknet-mark.svg` lewat `scripts/make-icon.ps1` dan `tauri icon`.
