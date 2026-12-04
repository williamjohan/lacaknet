# Video promosi (Remotion + narasi ElevenLabs)

Dua video, bahasa Indonesia, ±30 detik, vertikal 9:16 (TikTok/Reels/Shorts) + versi 16:9 (YouTube/Discord).
Visual = UI asli LacakNet yang dianimasikan (bukan rekaman layar). Narasi = ElevenLabs, suara Indonesia,
santai dan jelas. Angka ditulis sebagai kata supaya dibaca benar oleh TTS.

Catatan posisi: jangan menyebut "tembus blokir". Bingkainya: *cari tahu kenapa tidak bisa konek, lalu perbaiki*.

## 1. Segmen gamer: "Login timeout?"

Sasaran: pemain private server (RO, Lineage, MU, Minecraft) dan admin komunitas.

| Detik | Layar | Narasi |
|---|---|---|
| 0–3 | Layar login game: "Connection timed out" berkedip, chat grup "kok aku bisa masuk?" | Login timeout lagi? Padahal temanmu bisa masuk. |
| 3–6 | Zoom ke ikon LacakNet | Tenang, jangan langsung nyalahin server. |
| 6–11 | Ketik `play.servermu.com:6900`, klik SCAN | Buka LacakNet, ketik alamat dan port servernya, lalu scan. |
| 11–15 | Hasil: "Port tidak terjangkau", jalur putus di ISP | Ketahuan: koneksimu tersendat di jalur provider. |
| 15–20 | Toggle WARP → "Port terbuka · 38 ms" | Nyalakan WARP, sekali klik. Port terbuka, tiga puluh delapan milidetik. |
| 20–24 | Grafik ping 30 detik → "Mantap untuk main" | Cek ping tiga puluh detik. Stabil, siap war. |
| 24–27 | Lonceng di Server Saya → notifikasi "Server sudah online!" | Server lagi maintenance? Nyalakan lonceng, LacakNet kabari begitu online. |
| 27–30 | Logo + "Gratis untuk Windows" + link | LacakNet. Gratis. Berhenti nanya di grup, scan dulu. |

## 2. Segmen publik: "Situs tidak bisa dibuka?"

Sasaran: orang awam yang situs atau aplikasinya tiba-tiba tidak bisa dibuka.

| Detik | Layar | Narasi |
|---|---|---|
| 0–3 | Browser: "This site can't be reached" / halaman blokir | Situsnya tidak bisa dibuka? Atau malah muncul halaman blokir? |
| 3–6 | Logo LacakNet muncul | LacakNet cari tahu kenapa, dalam hitungan detik. |
| 6–10 | Ketik alamat situs, SCAN | Ketik alamat situsnya, lalu scan. |
| 10–15 | Hasil "Diblokir lewat DNS": DNS sekarang DIBAJAK vs DNS bersih TERHUBUNG | Ternyata jawaban DNS dari jaringanmu dipalsukan. |
| 15–20 | Klik "PAKAI DNS CLOUDFLARE" → status "Terlindungi", situs terbuka | Cukup satu klik. Situs terbuka lagi, dan di Windows sebelas, DNS-nya sekalian dienkripsi. |
| 20–25 | Panel "?" DNS / WARP / VPN | Bingung bedanya DNS, WARP, dan VPN? Tekan tanda tanya, semuanya dijelaskan dengan bahasa sederhana. |
| 25–30 | Logo + "Gratis · tanpa akun · tanpa iklan" + link | LacakNet. Cari tahu kenapa, perbaiki sekali klik. Gratis, link di bio. |

## Produksi

1. **Kunci ElevenLabs**: owner membuat API key (izin Text to Speech saja) dan menyimpannya sebagai
   environment variable Windows `ELEVENLABS_API_KEY`. Kunci tidak pernah ditulis di repo atau chat.
2. **Suara** (dipilih owner, 2026-12-04): segmen gamer **Pratama**, segmen publik **Nilasari**. Keduanya bisa dipakai
   di paket Starter; suara Voice Library tidak bisa dipakai lewat API di paket gratis.
3. **Narasi**: satu file audio per baris (supaya waktu animasi bisa mengikuti durasi tiap kalimat).
4. **Remotion**: proyek terpisah `C:\Users\willi\source\repos\lacaknet-video`, komponen UI meniru `ui/` LacakNet.
5. **Render**: MP4 9:16 dan 16:9 per segmen, plus versi tanpa narasi (teks saja) untuk autoplay tanpa suara.

Lisensi: paket gratis ElevenLabs tidak untuk penggunaan komersial dan wajib atribusi. Untuk materi promosi,
pakai paket berbayar terendah (Starter) selama bulan produksi.
