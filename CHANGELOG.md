# Catatan perubahan

LacakNet sebelumnya bernama **NetToggle** (v1.0.0 sampai v1.1.1).

## v1.2.1

- Riwayat pencarian di bawah kolom scan kini bisa dihapus per entri lewat tombol ×
- Halaman **Yang baru**: daftar perubahan tiap versi, terbuka sekali setelah update dan kapan saja lewat nomor versi di pojok kiri bawah
- Sheet bantuan dan dukungan kini terbuka dari atas (sebelumnya langsung ter-scroll ke bawah)

## v1.2.0

- Nama baru: **LacakNet** (sebelumnya NetToggle), dengan logo baru: kaca pembesar dengan garis ping
- Kode sumber terbuka di GitHub dengan lisensi GPL-3.0; unduhan dan update sekarang dari repo `williamjohan/lacaknet`
- Kode berbagi daftar server sekarang diawali `LN1.`; link berbagi memakai `lacaknet.vercel.app`
- Pengguna NetToggle: uninstall NetToggle dulu, lalu pasang LacakNet. Daftar Server Saya tidak ikut pindah, jadi catat alamatnya sebelum uninstall

## v1.1.1 (NetToggle)

- Bahasa di seluruh aplikasi dirapikan supaya lebih mudah dipahami (mis. "Pakai DNS Cloudflare", "Lewat WARP")
- Berbagi daftar server kini konsisten lewat link
- Formulir masukan lebih ringkas; info diagnostik bisa dilihat dulu sebelum dikirim
- Perbaikan kecil tampilan

## v1.1.0 (NetToggle)

- Enkripsi DNS (Windows 11): saat Secure DNS menyala, DNS-over-HTTPS bawaan Windows ikut aktif, jadi provider tidak bisa memalsukan jawaban DNS. Pengguna lama cukup klik "Aktifkan"
- Menu tray: nyalakan/matikan Secure DNS dan WARP tanpa membuka jendela
- Bagikan daftar server lewat link web; link atau kode bisa ditempel di kolom scan
- Formulir masukan langsung di aplikasi (info diagnostik opsional, bisa dilihat dulu sebelum dikirim)
- Segera hadir: sneak peek fitur yang sedang dipikirkan
- Catatan crash & error lokal (hanya di PC pengguna); tawaran kirim laporan setelah crash
- Deteksi VPN: memeriksa ulang otomatis saat VPN berubah, menampilkan negara keluar

## v1.0.0 (NetToggle)

Rilis publik pertama.

- Dokter koneksi: bandingkan DNS jaringan dengan DNS bersih (DoH), probe TLS/TCP sungguhan, kesimpulan + tombol perbaikan
- Secure DNS sekali klik (Cloudflare, Google, Quad9, AdGuard; IPv4 + IPv6) dan tes kecepatan DNS
- Cloudflare WARP: sambung/putus, registrasi otomatis
- Tes port server game (`host:port`), monitor ping 30 detik, cek rute
- Server Saya: simpan, cek semua, bagikan lewat kode, notifikasi saat server online (tray)
- Deteksi VPN dari aplikasi lain + negara yang terlihat oleh situs
- Tombol "?" penjelasan di setiap fitur
- Salin laporan untuk admin/grup komunitas
- Bahasa Indonesia & English, tema gelap & terang
- Update otomatis bertanda tangan; uninstall mengembalikan DNS ke otomatis
