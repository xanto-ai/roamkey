---
title: Menyalin dan menyeret file antara komputer Mac dan Windows
description: Salin file di satu komputer dan tempel di komputer lain, atau seret melewati tepi layar. Cara transfer bekerja, tempat file mendarat, dan batasannya.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Judul halaman tentang menyalin file ini, di samping logo RoamKey dengan latar gelap
product: 0.19.0
order: 7
guide: [copying-files]
related: [docs/clipboard-sync, docs/arranging-computers, docs/os-support]
---

Salin file atau folder di Finder pada macOS atau di File Explorer pada Windows, pindah ke komputer lain, lalu tempel. File hanya dikirim saat Anda menempel. Anda juga dapat menyeretnya melewati tepi layar. Ini berfungsi antara Mac dan komputer Windows. Fitur ini baru di Windows dan perlu diuji lebih lanjut, dan Linux belum mendukungnya.

![Dua file yang disalin di satu Mac muncul di folder pada Mac lain setelah ditempel](/media/files.en.webp)

## Salin dan tempel

File dan folder, satu atau banyak dan berapa pun ukurannya, dapat ditempel di komputer lain. Menyalin hanya mengumumkan daftar file. Byte-nya berpindah saat Anda menekan **⌘V** (macOS) atau **Ctrl+V** (Windows) di komputer penerima.

Di macOS:

1. RoamKey menahan ⌘V dan mengunduh file ke `~/Library/Caches/RoamKey/received/`.
2. RoamKey menaruhnya di pasteboard sebagai URL file biasa lalu meneruskan ⌘V ke aplikasi. Finder, atau aplikasi apa pun yang menerima file yang ditempel, menyalinnya ke tujuan.
3. Jika pengunduhan memakan waktu lebih dari 15 detik, RoamKey tidak menempel secara otomatis. RoamKey menampilkan notifikasi; tekan ⌘V lagi untuk menempel.

Windows bekerja dengan cara yang sama memakai Ctrl+V. File diunduh ke `%LOCALAPPDATA%\RoamKey\Cache\received\`, ditaruh di papan klip sebagai daftar file, lalu Ctrl+V diteruskan ke program.

Pengunduhan di atas 50 MB menampilkan notifikasi saat dimulai. Kegagalan juga menampilkan notifikasi dan dicatat di log.

## Sakelar untuk file

Menyalin file dan menyeretnya melewati tepi layar diatur oleh dua sakelar untuk setiap pasangan komputer: **Kirim file** (`file_send`) dan **Terima file** (`file_receive`). Keduanya independen dari sakelar untuk teks papan klip; lihat [Satu sakelar untuk setiap arah](/docs/clipboard-sync/#one-switch-for-each-direction).

![Empat sakelar berbagi dari satu koneksi di jendela Pengaturan: dua untuk papan klip dan dua untuk file, semuanya aktif](/media/window-sharing.en.webp)

File mengambil rute yang sama dengan teks. Ini termasuk komputer utama yang meneruskan antara dua komputer yang dikendalikan.

## Cara transfer bekerja

- **Pintasan.** Hanya ⌘V (macOS) atau Ctrl+V (Windows) polos yang ditahan. ⌘⇧V, Ctrl+Shift+V, dan Edit → Tempel di menu berperilaku seperti biasa.
- **Transport.** File dikirim lewat TLS di TCP, pada nomor port yang sama dengan lalu lintas input UDP (`4252` secara default). Komputer yang memulai koneksi input juga membuka koneksi TCP, jadi tidak perlu pemasangan tambahan. Koneksi diautentikasi dengan sertifikat yang sama; sertifikat server harus cocok dengan yang terlihat pada sesi input yang aktif.
- **Peneruskan.** Komputer di tengah mengalirkan file langsung dan tidak menulisnya ke disknya.
- **Ukuran.** File dialirkan dalam potongan, jadi ukurannya tidak memengaruhi pemakaian memori. Transfer berjalan di thread sendiri, jadi input tetap responsif selama penyalinan besar.
- **File yang diterima.** Dua unduhan terakhir tetap di cache sampai dimulai ulang, jadi menempel file yang sama lagi berfungsi tanpa unduhan kedua.
- **Ketersediaan.** Komputer sumber harus masih terhubung dan masih menyimpan file yang disalin saat Anda menempel.

## Komputer mana yang dapat ikut serta

macOS dan Windows mendukung transfer file, dalam semua kombinasi. Sebuah komputer mengumumkannya saat terhubung. Linux tidak ikut dalam penawaran atau penyeretan file, begitu pula komputer Windows yang menjalankan versi sebelum fitur ini. Keyboard, mouse, dan papan klip teks berfungsi seperti biasa dengan komputer itu.

Untuk komputer seperti itu, jendela pengaturan menonaktifkan **Kirim file** dan **Terima file** (tampak abu-abu) dan menampilkan "Komputer itu belum mendukung transfer file", atau "Komputer ini belum mendukung transfer file" jika komputer inilah yang tidak bisa. Nilai sakelar tidak diubah.

Jika Anda menyeret file ke komputer yang tidak dapat menerimanya, Anda mendapat notifikasi (notifikasi macOS, atau balon baki di Windows). Jika sebuah komputer mengumumkan penyalinan file ke komputer yang tidak dapat menerima file, sebuah catatan muncul di jendela pengaturan.

## Menyeret file melewati tepi layar

Menyalin dan menyeret file di Windows masih baru dan perlu diuji lebih lanjut. Harap maklum jika masih ada kekurangan, dan mohon [laporkan temuan Anda](https://github.com/xanto-ai/roamkey/issues).

Di Windows, pilih file atau folder di File Explorer atau di desktop, tahan tombol kiri, lalu seberangi tepi layar yang dikonfigurasi. Ikon kecil dengan nama dan jumlah mengikuti kursor di komputer lain. Lepaskan di atas jendela File Explorer atau desktop dan file disalin ke sana. Tekan Esc sebelum melepaskan untuk membatalkan. File sumber tetap di tempatnya, dan papan klip tidak disentuh.

![Di antara dua Mac: sebuah file diseret dari folder melewati tepi layar dan dijatuhkan ke folder di komputer lain; file aslinya tetap di tempatnya](/media/drag-file.webp)

Penyeretan berfungsi di kedua arah, antara Windows dan macOS dan antara dua komputer Windows.

## Menjatuhkan ke jendela program di Windows

Menjatuhkan ke jendela program, seperti area unggah di browser atau jendela obrolan, bersifat **eksperimental**. RoamKey menyerahkan file setelah semuanya tiba. Biarkan jendela dan kursor di tempat Anda melepaskan, dalam jarak beberapa piksel. Klik baru, penekanan tombol, atau gulir, jendela lain di depan, atau kursor yang sudah bergeser membatalkan penyerahan. Di macOS, kursor boleh digeser setelah melepaskan; di Windows tidak boleh.

Setelah penyerahan dibatalkan, file disimpan di `%LOCALAPPDATA%\RoamKey\Cache\drops\` dan ditampilkan di File Explorer. Folder di sana dibersihkan setelah satu hari. Hal yang sama terjadi saat Anda melepaskan di atas taskbar atau tempat lain yang tidak dapat menerima file. Program yang berjalan sebagai administrator juga tidak dapat menjadi tujuan penjatuhan.

## Nama file dan tautan di Windows

- **Nama file.** Nama yang tidak diizinkan Windows diubah saat tiba: karakter terlarang menjadi `_`, nama yang dicadangkan seperti `CON` mendapat `_`, spasi dan titik di akhir dihapus, dan nama yang terlalu panjang dipersingkat. Nama yang sudah ada diberi nomor (`report (1).txt`). Sebuah pemberitahuan mencantumkan apa yang diganti namanya. Jika path akhir akan lebih panjang dari 259 karakter, transfer gagal dan menyatakannya.
- **Symbolic link** dan junction tidak ditransfer. Folder yang diseret dan berisi tautan tidak ditransfer sama sekali, dan sebuah pemberitahuan menjelaskan alasannya. Saat menempel, tautan dikecualikan dan sisanya tiba dengan sebuah pemberitahuan.

## Batasan di Windows

- **Pemberitahuan memerlukan jendela atau ikon baki.** Pemberitahuan Windows adalah balon baki yang ditampilkan aplikasi RoamKey. Jika hanya layanan latar belakang yang berjalan (`roamkey daemon`), pemberitahuan tidak ditampilkan; log hanya mencatat bahwa pemberitahuan tidak ditampilkan, tanpa teksnya.
- **Controlled folder access.** Jika *Controlled folder access* di Windows Security diaktifkan (secara default mati), Windows dapat memblokir RoamKey menulis ke Desktop atau Documents dan menampilkan permintaannya sendiri. Ini belum diuji.
- **Tab File Explorer dan lokasi khusus.** Menjatuhkan ke jendela File Explorer dengan tab (Windows 11) hanya berfungsi jika RoamKey dapat mengetahui tab mana yang ada di bawah kursor. Jika tidak bisa, atau jika jendela menampilkan Home, This PC, pustaka, Recycle Bin, hasil pencarian, atau isi file zip, file masuk ke folder penerimaan (`%LOCALAPPDATA%\RoamKey\Cache\drops\`) dan ditampilkan di File Explorer. Lepaskan di atas ikon subfolder dan file masuk ke folder yang ditampilkan jendela, bukan ke subfolder. Ikon yang dijatuhkan di desktop ditempatkan oleh Windows, bukan di posisi kursor.
- **Penjatuhan besar** menampilkan pemberitahuan "menerima" setelah 50 MB tiba, tanpa ukuran total.

## Batasan di semua sistem

- **Tidak bersebelahan dengan komputer utama.** Menyeret file dari komputer yang dikendalikan yang tidak bersebelahan dengan komputer utama ke arah komputer utama tidak didukung, karena kursor harus melewati komputer lain yang dikendalikan. Gunakan salin dan tempel. Dua batasan penyeretan lainnya ada di [Menyusun komputer Anda](/docs/arranging-computers/#limits).
- **Data pertama yang lambat.** Transfer yang tidak menerima apa pun selama 30 detik dianggap sebagai koneksi yang terputus; ini juga berlaku antar-Mac. Data pertama sebuah transfer dapat memakan waktu hingga 2 menit, untuk memberi waktu bagi sistem meminta akses. File yang hanya ada di cloud (OneDrive, iCloud) dan memerlukan waktu lebih lama dari itu untuk diunduh sistem dapat dilaporkan sebagai koneksi yang terputus.
- **Teks.** Batasan teks papan klip ada di [Cara kerja sinkronisasi papan klip](/docs/clipboard-sync/#limits).
