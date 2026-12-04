// "Yang baru" (What's new): newest version first. Add a block here with every release
// (and the same text on the website, src/app/[lang]/dictionaries). The newest entry must match
// the app version, otherwise the sheet does not open on its own after an update.
// icon = a symbol id in index.html (without "i-"); color = cyan | violet | pink.
window.LN_WHATSNEW = [
  {
    v: "1.2.1",
    items: [
      { icon: "close", color: "pink",
        t: { id: "Hapus riwayat pencarian", en: "Clear recent searches" },
        d: { id: "Riwayat di bawah kolom scan bisa dihapus satu per satu lewat tombol ×.", en: "Remove any entry under the scan box with its × button." } },
      { icon: "gift", color: "violet",
        t: { id: "Halaman Yang baru", en: "What's new page" },
        d: { id: "Lihat perubahan tiap versi langsung di aplikasi. Terbuka sekali setelah update, dan kapan saja lewat nomor versi di bawah.", en: "See what changed in each version right in the app. Opens once after an update, and anytime from the version number below." } },
    ],
  },
  {
    v: "1.2.0",
    items: [
      { icon: "logo", color: "cyan",
        t: { id: "Nama baru: LacakNet", en: "New name: LacakNet" },
        d: { id: "Sebelumnya NetToggle. Logonya kini kaca pembesar dengan garis ping: cari tahu kenapa, lalu perbaiki.", en: "Formerly NetToggle. The new logo is a magnifier with a ping line: find out why, then fix it." } },
      { icon: "share", color: "violet",
        t: { id: "Link berbagi baru", en: "New share links" },
        d: { id: "Daftar server dibagikan lewat lacaknet.vercel.app; kodenya kini diawali LN1.", en: "Server lists are shared via lacaknet.vercel.app; codes now start with LN1." } },
    ],
  },
  {
    v: "1.1.0",
    items: [
      { icon: "lock", color: "cyan",
        t: { id: "DNS terenkripsi", en: "Encrypted DNS" },
        d: { id: "Di Windows 11, Secure DNS sekalian memakai DNS-over-HTTPS, jadi jawabannya tidak bisa dipalsukan.", en: "On Windows 11, Secure DNS also turns on DNS-over-HTTPS, so answers can't be spoofed." } },
      { icon: "tunnel", color: "violet",
        t: { id: "Kontrol dari tray", en: "Tray controls" },
        d: { id: "Nyalakan atau matikan Secure DNS dan WARP tanpa membuka jendela.", en: "Turn Secure DNS and WARP on or off without opening the window." } },
      { icon: "globe", color: "pink",
        t: { id: "Deteksi VPN", en: "VPN detection" },
        d: { id: "Mengenali VPN dari aplikasi lain dan menunjukkan kamu terlihat dari negara mana.", en: "Recognizes VPNs from other apps and shows which country you appear from." } },
    ],
  },
];
