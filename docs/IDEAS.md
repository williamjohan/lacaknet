# Ide, edge case & catatan bisnis

## Edge case yang ditemukan (belum ditangani)

- **Jaringan kantor/kampus.** Mengganti DNS bisa melanggar kebijakan tempat tersebut. Tampilkan peringatan ringan kalau DNS jaringan adalah IP privat yang memfilter (misalnya terdeteksi Fortinet).
- **Enkripsi DNS Windows 11 dengan `udpfallback=yes`.** Kalau DoH ke provider diblokir, Windows kembali ke DNS biasa supaya internet tidak putus; dokter koneksi tetap mendeteksi kalau jawabannya dipalsukan.
- **DoH diblokir.** Kalau 1.1.1.1:443 dan 8.8.8.8:443 diblokir, resolver bersih jatuh ke UDP 53 yang bisa dibajak transparan. Pertimbangkan tambahan DoH endpoint (Quad9, AdGuard) dan menandai hasil sebagai "kurang pasti".
- **Multi-adapter.** DNS diterapkan ke semua adapter Ethernet/Wi-Fi aktif yang punya gateway, tapi UI hanya menampilkan adapter pertama.
- **Uninstall + UAC.** Pengembalian DNS saat uninstall memunculkan UAC; kalau dibatalkan, DNS tetap di provider (uninstall tetap jalan).
- **Port login server game beragam.** Contoh: tes `ro3.playrotaku.com:6900` timeout, jadi port login tiap server harus dari admin komunitasnya (alasan Server Saya diisi pengguna, bukan preset bawaan).
- **Tes port beda IP.** Kalau DNS sistem dan bersih memberi IP berbeda (CDN) dan keduanya gagal, kesimpulannya masih generik ("Server tidak terjangkau").
- **Benchmark DNS lewat UDP 53.** Kalau ISP membajak UDP 53 secara transparan, angka benchmark mengukur resolver ISP, bukan provider. Bisa ditandai jika jawaban terlalu cepat (<3 ms) atau IP-nya tidak cocok dengan DoH.

- **Ping monitor = waktu connect TCP**, bukan ICMP atau ping in-game (UDP). Mendekati ping nyata, tapi game berbasis UDP bisa berbeda.
- **Traceroute ICMP.** Banyak router/server membuang ICMP, jadi "tidak menjawab" di akhir rute belum tentu putus; ringkasan sudah menyebut ini.
- **Notifikasi Windows** tampil atas nama aplikasi terpasang; saat `npm run dev` bisa tampil sebagai PowerShell.
- **Kunci update** (`%USERPROFILE%\.tauri\lacaknet.key`) wajib dibackup. Hilang = semua pengguna harus install ulang manual.

## Ide fitur

- Link scan `lacaknet://` baru berguna di Discord/WhatsApp jika ada halaman https perantara (custom scheme tidak bisa diklik di sana). Gabungkan dengan kanal rilis publik / GitHub Pages.
- Mode "tes port" untuk server game + perbandingan ping ke beberapa region.
- Riwayat hasil scan + ekspor laporan untuk dikirim ke admin server.
- White-label checker untuk pengelola server game (B2B), ditempel di launcher mereka.

## Catatan bisnis (2026-12-03)

- Strategi owner: sebar gratis lewat komunitas, donasi sukarela via Saweria/QRIS.
- Nilai unik = diagnosis "kenapa tidak bisa konek + cara memperbaikinya", bukan toggle DNS (banyak alternatif gratis).
- Hindari memasarkan sebagai alat "tembus blokir": posisi hukumnya abu-abu (Komdigi/UU ITE).
- Arah pengembangan berbayar yang mungkin: optimasi koneksi gamer (seperti ExitLag/GearUP, butuh server relay), atau B2B ke pengelola komunitas/server.
