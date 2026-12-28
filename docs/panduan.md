# Panduan pemilik AFFIX

Dokumen ini untuk Anda. Dokumen lain di proyek berbahasa Inggris karena dibaca agen. Laporan agen kepada Anda dan seluruh tampilan aplikasi tetap berbahasa Indonesia.

## 1. Persiapan sekali saja

### 1.1 Pasang program

| Program | Sumber | Pilihan saat memasang |
|---|---|---|
| Rust | rustup.rs | Tekan 1 (bawaan). Jika ditawari Visual Studio Build Tools, terima |
| Node.js LTS | nodejs.org | Bawaan |
| Git | git-scm.com | Bawaan |
| GitHub CLI | cli.github.com | Bawaan. Setelah terpasang, jalankan `gh auth login` |
| PostgreSQL | postgresql.org/download/windows | Kata sandi berisi huruf dan angka saja, port `5432` |

Buka PowerShell baru, lalu pasang Laravel CLI:

```powershell
powershell -ExecutionPolicy Bypass -c "irm https://laravel.com/install.ps1 | iex"
```

Jika gagal di PowerShell 5.1:

```powershell
Set-ExecutionPolicy -Scope Process Bypass -Force
iex ((New-Object Net.WebClient).DownloadString('https://laravel.com/install.ps1'))
```

Buka PowerShell baru lagi dan periksa. Baris terakhir harus diawali `Laravel CLI`:

```powershell
rustc --version; node --version; git --version; gh --version; laravel --version
```

Jika yang muncul versi Herd atau Composer, buka **Edit the system environment variables → Environment Variables → Path → Edit**. Pindahkan `%USERPROFILE%\.laravel\bin` ke atas folder Herd atau Composer, lalu buka PowerShell baru.

### 1.2 Buat proyek dan masukkan paket

Seluruh isi `affix-kit.zip` harus ada di folder proyek, tetapi Anda tidak perlu menyalinnya satu per satu. Perintah `Expand-Archive` meletakkan semuanya di tempat yang benar.

1. Unduh `affix-kit.zip` ke folder **Downloads**. Jangan diekstrak manual.
2. Buka PowerShell, lalu buat proyeknya. Ganti `D:\Proyek` jika lokasinya berbeda:

```powershell
New-Item -ItemType Directory -Force D:\Proyek; cd D:\Proyek
laravel new affix --rust
cd affix
```

3. Masukkan paket ke dalam proyek:

```powershell
Expand-Archive -Path "$HOME\Downloads\affix-kit.zip" -DestinationPath . -Force
```

4. Periksa. Keempat hasilnya harus `True`:

```powershell
Test-Path Cargo.toml, .claude\skills\draft\SKILL.md, docs\tasks\T01-foundation.md, PRODUCT.md
```

5. Ketik `notepad .env`, ubah enam baris ini, ganti `KATASANDI`, lalu simpan:

```ini
APP_NAME=AFFIX
APP_DEBUG=false
APP_URL=http://localhost:8000
APP_LOCALE=id
DATABASE_URL=postgres://postgres:KATASANDI@127.0.0.1/affix
SESSION_ENCRYPT=true
```

`CLAUDE.md` bawaan Laravel memang tertimpa. Versi paket ini tetap memuat aturan bawaannya lewat `AGENTS.md`.

### 1.3 Buat repository GitHub

1. Buka `github.com/new`.
2. Isi **Repository name** dengan `affix`, lalu pilih **Public** atau **Private**. Repository saat ini publik, jadi kode dan dokumennya bisa dibaca siapa saja. Data asli dan kunci layanan tidak pernah masuk ke sana.
3. Jangan centang README, .gitignore, atau license. Klik **Create repository**.
4. Jalankan perintah ini, ganti `USERNAME`:

```powershell
git init; git config core.hooksPath .githooks
git add -A; git commit -m "(chore) initial project setup"; git branch -M main
git remote add origin https://github.com/USERNAME/affix.git
git push origin main:staging
git push -u origin main
```

Branch `staging` selalu menerima perubahan lebih dulu, baru `main`. Hook di `.githooks/` menolak urutan sebaliknya.

### 1.4 Periksa Claude Code

```powershell
claude update
claude mcp list
claude
```

Saat pertama kali dibuka, Claude Code menanyakan apakah Anda memercayai folder ini. Pilih **Yes**. Setelah itu, ketik `/skills`. Pastikan yang berikut tersedia:

| Yang dicari | Sumber |
|---|---|
| `draft`, `build`, `style`, `check`, `save`, `fix` | Paket ini |
| `impeccable` | pbakaus/impeccable |
| `design-taste-frontend` | Leonxlnx/taste-skill |
| `playwright` di hasil `claude mcp list` | Playwright MCP |

Impeccable bisa mengirim telemetri anonim tentang arah desain yang dipilih. Untuk mematikannya, jalankan `npx impeccable telemetry off`.

## 2. Alur setiap tugas

| Langkah | Perintah | Yang Anda lakukan |
|---|---|---|
| 1. Rencana | `/draft T01` | Baca ringkasannya. Balas `setuju` atau minta perubahan |
| 2. Bersihkan konteks | `/clear` | — |
| 3. Bangun sampai selesai | `/build T01` | Setujui permintaan izin `git push`. Khusus tugas UI, masuk sendiri jika browser meminta login |
| 4. Uji manual | — | Ikuti langkah dari laporan. Jika ada masalah, ketik `/fix <gejala>` |
| 5. Tutup sesi | `/exit` | Buka sesi tugas berikutnya dengan perintah dari laporan |

Setiap laporan agen ditutup dengan bagian **Langkah Anda sekarang**: posisi pekerjaan, langkah bernomor dengan perintah siap salin, rekomendasi, dan keputusan yang menunggu Anda. Jika pekerjaan gagal atau terhenti, bagian itu juga menyebut cara melanjutkannya. Cukup ikuti bagian itu.

Setelah rencana disetujui, `/build` menjalankan sisanya sendiri tanpa perlu diingatkan:

1. Membangun fitur dan memperbarui semua dokumentasi yang terdampak, termasuk `README.md`.
2. `/style` untuk tugas UI, lalu `/check`. Temuan `WAJIB` diperbaiki dan ditinjau ulang sampai `LAYAK DISIMPAN`.
3. `/save`: pemeriksaan akhir, commit berformat `(jenis) ringkasan` tanpa co-author, push ke `staging`, menunggu CI lolos, lalu push ke `main`. Hasil di GitHub diperiksa setelah setiap push, dan konflik diselesaikan tanpa memaksa.

Jika tugas mengubah database, laporannya meminta Anda menjalankan `laravel migrate`. Untuk mencoba dengan data contoh, jalankan `laravel db:seed` selagi belum ada produk.

`/fix` juga berakhir dengan `/save`. Jika sesi terputus, jalankan sendiri langkah yang belum selesai, misalnya `/check T01` atau `/save T01`.

**Model otomatis:** rencana dan tinjauan memakai Opus 5.6 effort `high`, sedangkan penyimpanan memakai Sonnet 5.6 effort `medium`. Model untuk membangun dan mendesain mengikuti perintah sesi di bagian 3.

**Pembagian skill desain**

| Alat | Tugasnya |
|---|---|
| impeccable | Merancang, mengaudit, dan memoles. Dipakai di setiap tugas UI |
| design-taste-frontend | Mencari arah visual di T02 dan mengkritik layar utama. Tidak boleh mengganti `DESIGN.md` |
| Playwright MCP | Membuka aplikasi sungguhan, menguji ukuran layar, keyboard, dan error |

Anda tidak perlu memanggil ketiganya sendiri. `/style` yang mengaturnya.

## 3. Urutan, model, dan effort

Buka satu sesi baru untuk setiap tugas.

| Tugas | Hasil | UI | Perintah sesi |
|---|---|---|---|
| T01 | Fondasi dan login pemilik | — | `claude --model claude-opus-5-6 --effort medium` |
| T02 | Sistem desain dan kerangka aplikasi | Ya | `claude --model claude-opus-5-6 --effort high` |
| T03 | Database dan model | — | `claude --model claude-sonnet-5-6 --effort medium` |
| T04 | Mesin status | — | `claude --model claude-opus-5-6 --effort high` |
| T05 | Produk dan bahan | Ya | `claude --model claude-sonnet-5-6 --effort medium` |
| T06 | Layanan AI teks | Ya | `claude --model claude-opus-5-6 --effort medium` |
| T07 | Riset dan ide | Ya | `claude --model claude-sonnet-5-6 --effort high` |
| **T08** | **Brief manual. Sistem mulai bisa dipakai** | Ya | `claude --model claude-opus-5-6 --effort high` |
| T09 | Produksi, review, dan jadwal | Ya | `claude --model claude-opus-5-6 --effort medium` |
| T10 | Kirim ke Telegram | Ya | `claude --model claude-sonnet-5-6 --effort low` |
| T11 | Login TikTok | Ya | `claude --model claude-opus-5-6 --effort high` |
| T12 | Metrik, komisi, dan biaya | Ya | `claude --model claude-opus-5-6 --effort medium` |
| T13 | Evaluasi dan beranda | Ya | `claude --model claude-sonnet-5-6 --effort high` |
| T14 | Pengerasan keamanan dan kualitas | Ya | `claude --model claude-opus-5-6 --effort high` |
| T15 | Backup dan sekali klik | — | `claude --model claude-sonnet-5-6 --effort medium` |

Naikkan effort satu tingkat hanya jika tugas gagal dua kali. Hindari `max`.

## 4. Kunci layanan, diisi saat dibutuhkan

Tulis kunci hanya di `.env`. Jangan ditempel ke Claude Code.

### Sebelum T06: Gemini
1. Buka `aistudio.google.com`, lalu masuk dengan akun Google.
2. Klik **Get API key**, lalu **Create API key**. Jangan aktifkan penagihan.
3. Tambahkan ke `.env`:

```ini
AI_PROVIDER=gemini
GEMINI_API_KEY=kunci-anda
```

4. Hentikan `laravel dev` dengan Ctrl+C, jalankan `laravel migrate`, lalu jalankan `laravel dev` lagi.
5. Buka **Pengaturan**, lalu klik **Uji sambungan AI**. Statusnya harus menjadi berhasil dan angka permintaan hari ini bertambah.

Tanpa kunci, aplikasi tetap berjalan. Permintaan ide atau brief yang gagal, misalnya karena kuota habis, bisa diselesaikan dengan salin-tempel di layar **Ide** atau di halaman kontennya: klik **Salin prompt**, tempel ke aplikasi AI lain, lalu tempel jawabannya ke kolom **Tempel jawaban AI** dan klik **Simpan jawaban**. Uji sambungan tidak memakai salin-tempel.

### Sebelum T10: Telegram
1. Di Telegram, cari **@BotFather** yang bercentang biru, lalu kirim `/newbot`.
2. Isi nama `AFFIX`, lalu username bebas yang berakhiran `bot`.
3. Salin tokennya ke `.env` sebagai `TELEGRAM_BOT_TOKEN=token-anda`.
4. Hentikan `laravel dev` dengan Ctrl+C, lalu jalankan lagi.
5. Buka bot Anda di Telegram, tekan **Mulai** (atau **Start**), lalu kirim `halo`.
6. Di AFFIX, buka **Pengaturan**, klik **Cari chat**, lalu klik **Pakai chat ini** di samping nama Anda. Grup tidak ditampilkan. Pencarian hanya menemukan pesan 24 jam terakhir.
7. Klik **Kirim pesan uji**. Pesannya harus muncul di Telegram.

Tanpa token, brief tetap bisa disalin dan dicetak.

### Sebelum T11: TikTok
1. Buka `developers.tiktok.com`, masuk, klik ikon profil, lalu **Manage apps**.
2. Klik **Connect an app** dan isi datanya dengan nama `AFFIX`.
3. Ubah sakelar di samping nama aplikasi ke **Sandbox**, klik **Create Sandbox**, beri nama `local`, lalu **Confirm**.
4. Tambahkan produk **Login Kit** dan **Display API**.
5. Di Login Kit, pilih platform **Desktop** dan isi redirect URI persis: `http://localhost:8000/auth/tiktok/callback/`
6. Pastikan scope `user.info.basic` dan `video.list` aktif, lalu klik **Apply changes**.
7. Buka **Sandbox settings → Target users → Add account**, lalu masuk dengan akun affiliate Anda.
8. Salin **Client key** dan **Client secret** milik sandbox ke `.env`:

```ini
TIKTOK_CLIENT_KEY=key-anda
TIKTOK_CLIENT_SECRET=secret-anda
TIKTOK_REDIRECT_URI=http://localhost:8000/auth/tiktok/callback/
```

Target user baru bisa butuh waktu sampai satu jam untuk muncul. Susunan menu TikTok juga bisa berubah.

## 5. Peta dokumen

| Berkas | Isi |
|---|---|
| `CLAUDE.md` | Aturan inti, selalu dibaca agen |
| `.claude/rules/` | Struktur folder, kualitas kode, keamanan, dan desain, dimuat sesuai berkas yang dikerjakan. `delivery.md` (dokumentasi, commit, push) selalu dimuat |
| `.githooks/` | Penjaga format commit, larangan co-author, dan urutan push |
| `.claude/skills/` | Enam perintah workflow |
| `PRODUCT.md`, `DESIGN.md` | Arah produk dan sistem desain. `DESIGN.md` dibuat di T02 |
| `docs/spec/` | Spesifikasi beku |
| `docs/tasks/` | 15 tugas |
| `docs/plans/` | Rencana sementara, dihapus saat tugas disimpan |
| `docs/workflow/` | Progres dan keputusan |

**Mengubah spec:** agen menulis usulan berstatus `Proposed` di `docs/workflow/decisions.md`. Ubah menjadi `Accepted` atau `Rejected`, lalu ketik `Lanjutkan sesuai decisions.md terbaru.`

**Menambah fitur setelah T15:** buat `docs/tasks/T16-nama-fitur.md` dengan format yang sama, tambahkan barisnya ke `progress.md`, lalu jalankan alur yang sama.

## 6. Jika tersangkut

| Gejala | Tindakan |
|---|---|
| Bingung harus melakukan apa | Ketik `Apa langkah saya sekarang?` |
| Sesi panjang dan mulai melenceng | `/clear`, lalu ulangi perintah terakhir dengan kode yang sama |
| Rencana terasa rumit | Balas `Sederhanakan. Hapus yang tidak diminta tugas ini.` |
| Tampilan terasa biasa saja | Sebutkan layar dan bagian yang mengganggu, lalu ulangi `/style` |
| Port 8000 terpakai | Tutup terminal lama yang masih menjalankan aplikasi |
| "Kesalahan 500" setelah tugas baru selesai | Jalankan `laravel migrate:status`. Jika ada yang `pending`, jalankan `laravel migrate`, lalu coba lagi. `laravel dev` tidak memperbarui database |
| Database tidak tersambung | Tekan Win+R, ketik `services.msc`, lalu jalankan layanan PostgreSQL |
| Push ditolak hook | Baca alasannya di layar. Jangan pakai `--no-verify`. Ketik `/save <tugas>` agar agen menyelesaikannya |
| Kuota Gemini habis | Tunggu kuota terisi lagi, atau selesaikan permintaannya dengan salin-tempel: ide di layar Ide, brief di halaman kontennya. Sisa kuota ada di tautan AI Studio pada layar Pengaturan |
| Permintaan AI terus menunggu | Pastikan `laravel dev` masih berjalan. Program itu yang mengirim permintaannya. Saat Gemini padat, tunggu sampai 4 menit: setelah 2 menit tanpa jawaban, AFFIX mencoba model yang lebih ringan |
| Pengiriman ke Telegram terus berjalan | Pastikan `laravel dev` masih berjalan. Kalau Telegram meminta jeda, AFFIX menunggu lalu melanjutkan sendiri |
| Chat Telegram tidak ditemukan | Buka bot Anda, tekan **Mulai**, kirim `halo`, lalu klik **Cari chat** lagi |
| Telegram menolak token bot | Salin ulang token dari @BotFather ke `.env`, lalu jalankan ulang `laravel dev` |

## 7. Memakai aplikasi

### Riset dan ide
1. Tambahkan produk di **Produk**. Faktanya menjadi satu-satunya dasar klaim, sedangkan komisi, jumlah terjual, penilaian, dan sumber bahannya menentukan skor ide.
2. Buka **Riset**, klik **Tambah catatan**, lalu isi tautan, hook, format, dan alasan berhasil dari satu video yang ramai. Catatan tanpa produk berlaku untuk semua produk. Setiap permintaan ide memakai paling banyak 5 catatan: milik produk itu dulu, lalu yang terbaru. Tautannya tidak dikirim ke AI.
3. Buka **Ide**, pilih produk, lalu klik **Buat 5 ide**. Daftarnya terisi sendiri begitu jawaban datang, dengan skor tertinggi di atas. Untuk melihat ide dan permintaan terakhir satu produk saja, pilih produknya lalu klik **Lihat ide produk ini**.
4. Buka satu ide untuk melihat asal skornya: komisi per order, jumlah terjual, bahan rekaman, dan kekuatan visual, masing-masing paling banyak 25. Jumlah terjual yang belum diisi mendapat 4 poin. Penilaian di bawah 4,5 mengurangi 8 poin, sedangkan penilaian kosong tidak mengurangi.
5. Klik **Pilih ide** dengan mode Manual, atau isi alasan lalu klik **Tolak ide**. Ide yang ditolak ada di saringan **Ditolak** dan bisa dikembalikan. Mode AI masih terkunci.

Skor ide yang belum dipilih ikut berubah saat data produk disimpan. Skor ide yang sudah dipilih tetap. Ide dari produk yang diarsipkan tidak ditampilkan sampai produknya dikembalikan.

### Brief
1. Buka konten yang sudah dipilih, lalu klik **Buat brief**. Semua konten yang sudah dipilih ada di **Konten**, dikelompokkan menurut status.
2. Tunggu sampai brief muncul. Kalau sah, status konten berubah sendiri dari Terpilih menjadi Brief siap. Klaim hanya boleh memakai data produk yang sudah diisi.
3. Baca dari **Persiapan** sampai **Upload**. Centang pada adegan hanya penanda saat merekam dan hilang saat halaman dimuat ulang atau brief berganti versi.
4. Klik **Pakai hook ini** untuk mengganti hook. Gerakan, teks layar, dan narasi adegan 1 ikut diganti. Hook yang terlalu panjang untuk adegan 1 ditolak beserta alasannya.
5. Klik **Sunting** untuk mengubah isinya, atau **Buat ulang dengan AI** untuk meminta yang baru. Setiap perubahan menjadi versi baru. Versi lama ada di **Versi brief** dan bisa disunting menjadi versi baru.
6. Pakai **Salin narasi**, **Salin caption**, atau **Salin brief lengkap** untuk memindahkan teksnya, dan **Tampilan cetak** lalu **Cetak brief** untuk mencetaknya.
7. Klik **Kirim ke Telegram** untuk membaca brief di HP. Yang dikirim adalah versi yang dipakai sekarang, satu pesan per bagian. Bagian yang sangat panjang dilanjutkan di pesan berikutnya dengan tanda "(lanjutan)".

Kalau pengiriman berhenti di tengah, halaman konten menyebut pesan keberapa dan alasannya. Klik **Kirim sisanya** untuk melanjutkan dari pesan itu. Kalau sambungan terputus tepat saat mengirim, pesan itu bisa muncul dua kali di Telegram.

Kalau brief berganti versi saat masih dikirim, sisa versi lama tidak dikirim lagi. Pesan yang sudah sampai tetap ada di Telegram. Klik **Kirim ke Telegram** untuk mengirim versi baru dari awal.

Kalau jawaban AI melanggar aturan dua kali, halaman konten menampilkan masalahnya. Klik **Perbaiki sendiri** untuk membetulkannya di formulir. Kalau sumber bahan produk masih kosong, brief tetap bisa dibuat, tetapi produksi belum bisa dimulai.

### Produksi sampai tayang
Semua langkah ada di halaman konten, dan langkah berikutnya selalu di bagian atas.

1. Klik **Mulai produksi** setelah brief siap. Kalau tombolnya tidak ada, isi dulu sumber bahan di halaman produk.
2. Rekam dan sunting videonya, lalu klik **Pilih video**. Berkasnya MP4 atau MOV, paling besar 500 MB, dan harus selesai terkirim dalam 10 menit. Biarkan halamannya terbuka. Unggahan yang terhenti tidak tersimpan, jadi pilih lagi videonya.
3. Putar videonya di halaman itu, lalu klik **Lanjut ke Review**. Selama Produksi, video bisa diganti dengan **Ganti video**. Berkas lama tetap ada di komputer.
4. Centang checklist setelah memastikan isinya, lalu klik **Simpan checklist**. Kalau videonya perlu diperbaiki, isi catatan lalu klik **Minta revisi**. Konten kembali ke Produksi dan checklist dikosongkan. Kalau halaman ini terbuka di dua tab dan videonya diganti di salah satunya, centang dari tab lama ditolak.
5. Setelah checklist lengkap, periksa waktu tayang yang disarankan lalu klik **Simpan jadwal**. Sarannya Selasa, Kamis, atau Sabtu pukul 19.00 WIB berikutnya yang masih kosong. Itu tebakan awal, bukan hasil data Anda.
6. Ikuti langkah **Jadwalkan di TikTok Studio**. AFFIX tidak mengunggah ke TikTok. Kalau batal, isi alasan lalu klik **Batalkan jadwal**, dan batalkan juga di TikTok Studio.
7. Setelah videonya tayang, buka videonya di browser, salin alamatnya, lalu tempel di **Tautan video**. Tautan pendek seperti `vt.tiktok.com` ditolak. Waktu di masa depan atau sebelum kontennya dibuat di AFFIX juga ditolak. Periksa keduanya, karena tautan dan waktu tidak bisa diubah setelah disimpan.

**Kalender** menampilkan jadwal dan video tayang per minggu. **Arsipkan konten** dipakai untuk konten yang batal dibuat dan tidak bisa dikembalikan. **Riwayat status** di bagian bawah menyimpan setiap perubahan beserta alasan dan catatan revisinya.
