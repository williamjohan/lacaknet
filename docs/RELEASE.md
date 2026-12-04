# Cara merilis versi baru

Aturan utama: **tidak ada rilis yang dipublikasikan sebelum owner bilang "publish"**.
Membangun installer dan mengunggahnya sebagai *draft* boleh kapan saja, karena draft tidak terlihat
oleh siapa pun: web, link download, dan update otomatis tetap memakai versi lama.

```
build (release.ps1) → draft (publish.ps1) → owner menguji → "publish" → publish.ps1 -Publish
```

## Yang dibutuhkan (sekali saja)

| Apa | Di mana |
|---|---|
| Rust, Node.js, `npm install` di repo ini | PC build |
| GitHub CLI (`gh`), sudah `gh auth login` | PC build |
| Kunci tanda tangan update `lacaknet.key` (tanpa password) | `%USERPROFILE%\.tauri\` (**jangan pernah di-commit**; backup di tempat aman, hilang = semua pengguna harus install ulang manual) |

## Langkah

### 1. Tulis catatan perubahan
Di `CHANGELOG.md` (repo ini; kode dan rilis ada di satu repo `williamjohan/lacaknet`), tambahkan bagian paling atas:

```markdown
## v1.1.1

- Perubahan 1
- Perubahan 2
```

Lalu isi **"Yang baru"** (tampil di aplikasi dan di web, sengaja tanpa link ke GitHub):

- Aplikasi: tambahkan blok versi baru di paling atas `ui/whatsnew.js` (ikon + warna + teks id/en). Versinya harus sama dengan versi rilis, kalau tidak, sheet tidak terbuka otomatis setelah update.
- Web: blok yang sama di `news.versions` pada `lacaknet-web/src/app/[lang]/dictionaries/id.ts` dan `en.ts`. Deploy web **setelah** rilis dipublikasikan, supaya badge "Baru di vX" tidak mendahului unduhannya.

Commit & push.

### 2. Build installer bertanda tangan
Di repo ini (PowerShell):

```powershell
powershell -ExecutionPolicy Bypass -File scripts\release.ps1 -Version 1.1.1 -Notes "Ringkasan satu kalimat untuk banner update"
git commit -am "Release v1.1.1"
git push
```

Hasilnya di `dist\release\v1.1.1\`: `*_setup.exe` (untuk download), `*_update.exe` (salinan identik
untuk update otomatis, supaya angka download di web hanya menghitung download sungguhan),
`latest.json`, dan `SHA256.txt`.

### 3. Unggah sebagai draft

```powershell
powershell -ExecutionPolicy Bypass -File scripts\publish.ps1 -Version 1.1.1
```

### 4. Uji
Pasang `dist\release\v1.1.1\LacakNet_1.1.1_x64-setup.exe` di atas versi lama, lalu cek minimal:
- versi di footer benar, scan satu situs, nyalakan/matikan Secure DNS dan WARP
- fitur yang berubah di rilis ini

### 5. Publikasikan (setelah yakin)

```powershell
powershell -ExecutionPolicy Bypass -File scripts\publish.ps1 -Version 1.1.1 -Publish -ConfirmVersion 1.1.1
```

`-ConfirmVersion` wajib sama dengan `-Version`; tanpa itu skrip menolak publish.

Setelah publish:
- pengguna melihat banner "Versi 1.1.1 tersedia" saat LacakNet dibuka berikutnya (atau dalam 6 jam)
- tombol Download di web pindah ke versi baru dalam ±10 menit
- cek: `https://github.com/williamjohan/lacaknet/releases/latest/download/latest.json` harus berisi versi baru

## Kalau ada yang salah

- **Belum publish:** hapus draft di GitHub (Releases → draft → Delete), perbaiki, ulangi dari langkah 2.
- **Sudah publish dan rusak:** rilis versi perbaikan (mis. 1.1.2) secepatnya. Jangan menghapus rilis
  yang sudah publik: `latest` akan jatuh ke rilis sebelumnya, tapi pengguna yang sudah update tetap di
  versi rusak sampai ada versi yang lebih tinggi.

## CI (nanti)

Kalau GitHub Actions dipasang, aturannya sama: workflow hanya **build + upload draft** (dipicu tag
atau manual), kunci tanda tangan disimpan sebagai *repository secret*, dan langkah publish tetap
manual (`publish.ps1 -Publish` atau tombol *Publish release* di GitHub oleh owner).
