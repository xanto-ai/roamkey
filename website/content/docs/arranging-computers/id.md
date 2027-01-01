---
title: Susun komputer Anda sesuai letaknya di meja
description: Seret ubin di kanvas komputer utama untuk menentukan tepi layar mana yang mengarah ke komputer mana. Cara ubin berpindah, cara kursor menyeberang, dan batasannya.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Judul halaman tentang menyusun komputer ini, di samping logo RoamKey dengan latar gelap
product: 0.19.5
order: 4
guide: [arranging-computers, typing-over-a-poor-connection]
related: [docs/adding-a-computer, docs/changing-the-host, docs/os-support]
---

Di komputer utama, jendela utama menampilkan kanvas dengan satu ubin untuk setiap komputer. Seret ubin hingga sesuai dengan letak komputer di meja Anda. Dua ubin yang berbagi satu tepi bertetangga: dorong kursor melewati tepi itu dan kursor berpindah ke komputer yang satunya. Susunan disimpan secara otomatis.

![Menyeret ubin sebuah komputer ke sisi lain di kanvas; garis putus-putus menunjukkan tempat ubin akan mendarat](/media/arrange.en.webp)

## Ubin

Ubin komputer utama sendiri diberi tanda **Komputer utama**. Setiap ubin menampilkan nama komputer di atas wallpaper desktop komputer itu sendiri, yang secara default tampil tajam. Arahkan kursor ke sebuah ubin dan wallpaper berubah menjadi kaca buram dalam sekitar 0,2 detik; jauhkan kursor dan wallpaper kembali tajam. Ubin komputer ini di layar pertama dan di jendela komputer yang dikendalikan berperilaku sama. Ubin yang tidak terhubung tampil abu-abu dan bertuliskan "Offline".

## Tempat komputer baru mendarat

Ubin berada pada kisi dengan sel-sel yang sama besar, satu sel untuk setiap komputer. Tidak ada batas jumlah komputer yang dapat Anda susun.

Komputer yang Anda seret masuk mendarat di tempat Anda melepaskan kartunya. Komputer yang Anda tambahkan dengan **Tambahkan** di menu kartunya menempati sel kosong terdekat dari komputer utama yang bersentuhan dengan komputer yang sudah ada di kanvas, jadi komputer yang ditambahkan satu per satu dengan cara ini mendarat sesuai urutan Anda menambahkannya. Empat yang pertama mendarat di kanan, lalu kiri, lalu bawah, lalu atas komputer utama. Yang berikutnya mengisi sudut dan lingkaran berikutnya ke arah luar.

![Susunan berkembang dari tiga komputer dalam satu baris menjadi lima, lalu sembilan di sekitar komputer utama, dan kursor mengunjungi semuanya lewat sisi yang mereka bagi bersama](/media/grid-nine.webp)

## Memindahkan ubin

- Seret sebuah ubin (termasuk ubin komputer utama sendiri) lalu lepaskan. Garis putus-putus menunjukkan tempat ubin akan mendarat. Jatuhkan di tengah ubin lain dan keduanya bertukar tempat. Jatuhkan di antara dua ubin yang bersebelahan, berdampingan atau atas-bawah, di dekat tepi yang sama-sama mereka miliki, dan ubin itu masuk di antara keduanya: ubin di satu sisi bergeser satu sel ke luar, dan semuanya tetap pada urutannya. Jatuhkan di ruang kosong dan ubin mendarat di tempat terdekat yang bersentuhan dengan komputer lain.
- Atau pilih sebuah ubin lalu tekan tombol panah, atau buka menu pada ubin dan pilih **Pindahkan ke kiri**, **Pindahkan ke kanan**, **Pindahkan ke atas**, atau **Pindahkan ke bawah**. Ubin bergeser satu sel, atau bertukar dengan komputer di sel itu. Jika sel itu tidak dapat dipakai, ubin pindah ke tempat terdekat yang dapat dipakai ke arah itu. Jika tidak ada, Anda melihat "Tidak ada ruang di sisi itu".
- Komputer selalu tetap dalam satu blok yang terhubung. Jika sebuah perpindahan akan membuat satu komputer berdiri sendiri, komputer itu ditarik kembali ke komputer lain. Garis putus-putus menunjukkan tempat akhirnya.
- Susunan baru langsung berlaku untuk kursor dan disimpan secara otomatis. Susunan tetap sama setelah dimulai ulang, dan saat komputer offline lalu kembali.

![Sebuah ubin diseret ke antara dua komputer, dan ubin-ubin di satu sisi bergeser memberi tempat untuknya](/media/window-insert.en.webp)

## Memindahkan kursor antarkomputer

Dorong kursor melewati tepi yang dimiliki bersama oleh dua ubin dan kursor berpindah ke tetangganya, pada ketinggian atau lebar yang sesuai. Sudut tidak saling terhubung, dan tepi tanpa tetangga menahan kursor di dalam layar.

Kursor dapat melintasi beberapa komputer berturut-turut (komputer utama, lalu B, lalu C) dan kembali lewat jalur yang sama. Yang dipakai selalu keyboard dan mouse komputer utama. Komputer dengan beberapa monitor dihitung sebagai satu ubin; kursor menyeberang di tepi terluar seluruh desktopnya.

Teks papan klip juga dibagikan dengan komputer yang tidak bersebelahan dengan komputer utama, sesuai sakelar yang biasa. Menyalin dan menyeret file berfungsi antara Mac dan komputer Windows; lihat [Menyalin dan menyeret file](/docs/copying-files/).

Jika sebuah komputer di jalurnya offline, kursor melewatinya dalam garis lurus ke komputer online berikutnya. Komputer yang hanya dapat dicapai dengan memutari komputer offline itu untuk sementara tidak dapat dicapai. Ubinnya menampilkan "Komputer di jalurnya offline, jadi kursor belum bisa sampai ke tujuan".

![Satu komputer offline, dan ubin di belakangnya menyatakan bahwa kursor belum bisa sampai ke sana](/media/window-unreachable.en.webp)

## Menu pada ubin

- **Identifikasi** membuat komputer itu menampilkan namanya di layarnya sendiri selama beberapa detik. Fungsi ini hanya tersedia untuk komputer yang menjalankan versi dengan fungsi ini.
- **Detail…** membuka **Pengaturan** dengan baris komputer itu terbuka.
- **Hapus** meminta konfirmasi lalu mengeluarkan komputer dari kanvas; komputer itu tidak lagi ditambahkan di komputer utama ini. Komputer itu kembali ke layar utamanya, dan yang lain merapat menutup celah. Komputer itu tidak kembali dengan sendirinya: setelah **Temukan** berikutnya, ia muncul lagi di bawah **Komputer yang menunggu ditambahkan**, dan Anda harus menambahkannya lagi. Setelah itu ia ditempatkan dari awal, bukan di sel lamanya. Komputer utama tidak dapat dihapus, begitu pula komputer yang Anda tambahkan lewat alamat IP (hapus yang itu di **Pengaturan**).

![Menu yang terbuka pada sebuah ubin dengan empat perintah pindah, serta “Identifikasi”, “Detail”, dan “Hapus”](/media/window-menu.en.webp)

**Sesuaikan ke jendela**, tombol di kanvas, mengubah skala kanvas. Dengan banyak ubin, Anda dapat memperbesar dan menggulir.

Opsi **Posisi** pada sebuah koneksi (di **Pengaturan** dan di command line) masih berfungsi. Kini artinya "sel tepat di sebelah komputer utama di sisi itu". Jika sudah ada komputer di sana, keduanya bertukar tempat.

## Wallpaper pada ubin

Sebuah ubin dapat menampilkan dua hal, dan keduanya dikirim dengan cara berbeda.

- **Wallpaper yang tajam.** Setiap komputer membuat versi wallpaper yang diperkecil, paling besar 640 piksel pada sisi terpanjang. Komputer utama mengambilnya lewat koneksi terenkripsi, dan hanya dari komputer yang saat itu terhubung dengannya. Wallpaper tidak pernah dimasukkan ke pengumuman jaringan lokal dan tidak pernah ditawarkan ke komputer yang masih menunggu ditambahkan atau ke komputer lain mana pun. Wallpaper hanya disimpan di memori, bukan di disk dan bukan di log. File wallpaper itu sendiri tidak pernah meninggalkan komputer. Komputer utama mengambilnya saat komputer terhubung dan saat warnanya berubah, serta memintanya lagi setiap 30 detik; tanpa jendela yang terbuka, tidak ada yang diambil. Kedua komputer perlu versi ini: terhadap versi yang lebih lama, ubin tetap memakai blok warna.
- **Blok warna.** Setiap komputer juga menghitung 40 blok warna (8 ke samping, 5 ke bawah; masing-masing adalah warna rata-rata bagian wallpapernya) dan memasukkannya ke pengumumannya di jaringan lokal. Hanya 40 warna ini yang bersifat publik. Tidak ada yang dapat dibaca sebagai teks atau wajah dari 40 blok, tetapi perangkat lain di jaringan yang sama dapat melihatnya.

Sebelum versi tajam tiba, ubin menampilkan versi buram yang dibuat dari 40 blok warna. Jika sama sekali tidak ada wallpaper, ubin diberi warna sendiri yang tidak pernah berubah untuk komputer itu.

Jika wallpaper tersedia dalam versi terang dan gelap, ubin menampilkan yang ada di desktop komputer itu: versi yang Anda tetapkan di pengaturan sistem, atau jika tidak, versi yang sesuai dengan mode terang atau gelap. Pergantian wallpaper, atau mode terang dan gelap, sampai ke komputer utama dalam sekitar 20 detik, atau sampai sekitar 50 detik untuk versi tajam jika sebuah pengumuman hilang.

Wallpaper tidak dapat dibaca jika berupa warna polos, wallpaper video, atau salah satu dari beberapa format file. Wallpaper juga tidak dibaca jika file berada di tempat yang membuat macOS meminta izin: disk eksternal atau jaringan, folder Desktop, Documents, atau Downloads, dan iCloud. RoamKey tidak membaca dari sana, agar tidak muncul permintaan izin. Ubin menampilkan warnanya sendiri sampai Anda memindahkan file ke tempat lain.

Tidak ada sakelar untuk ini di antarmuka. Variabel lingkungan `ROAMKEY_NO_WALLPAPER`, yang dimaksudkan untuk pengujian, membuat komputer berperilaku seolah tidak memiliki wallpaper yang dapat dibaca: komputer itu tidak mengirim kedua bentuk.

## Mengetik lewat koneksi yang buruk

Saat Anda mengendalikan komputer lain, setiap penekanan tombol dan klik diberi nomor dan diulang sampai komputer itu mengonfirmasinya. Karena itu, putus sebentar di jaringan tidak membuat tombol hilang atau ganda: apa yang Anda ketik dijalankan sesuai urutan, begitu koneksi pulih.

- Jika koneksi terputus lebih dari 5 detik, mouse dan keyboard kembali ke komputer utama. Sebuah notifikasi menyebutkan berapa penekanan tombol yang tidak sampai dan untuk komputer mana, tidak pernah tombol apa. Tombol itu tidak diketik sendiri belakangan, karena saat itu Anda mungkin sedang bekerja di tempat lain. Lihat apa yang ada di komputer itu dan ketik lagi yang kurang.
- Pintasan untuk mengambil kembali mouse selalu berfungsi, juga saat koneksi terputus.
- Kedua komputer memerlukan versi dengan fitur ini. Dengan versi yang lebih lama di salah satu sisi, tombol berperilaku seperti sebelumnya.
- Fitur ini sudah diuji antar-Mac, belum di komputer Windows atau Linux sungguhan.

## Batasan

- Menyeret file dari satu komputer yang dikendalikan ke komputer lain yang dikendalikan tidak didukung; gunakan salin dan tempel. Menyeret file dari komputer utama melewati satu komputer ke komputer yang lebih jauh belum diverifikasi.
- Selama tombol mouse ditahan, misalnya saat memilih teks atau menyeret jendela, kursor tidak berpindah dari satu komputer yang dikendalikan ke komputer berikutnya. Kursor tetap berada di dalam tepi layar komputer pertama. Lepaskan tombol dan dorong lagi. Seretan file yang dimulai di komputer utama adalah pengecualian.
- Komputer yang menjalankan versi sebelum kanvas susunan berfungsi seperti sebelumnya. Komputer itu hanya dapat dimasuki jika berada tepat di sebelah komputer utama, dan tidak dapat dipakai sebagai jalur menuju komputer lain. Komputer itu tidak punya **Identifikasi** dan tidak dapat mengambil alih atau diambil alih sebagai komputer utama.
- Penyusunan beberapa komputer belum diuji di Linux. Kanvas, penyeberangan beberapa komputer, dan ubin wallpaper mungkin tidak berfungsi di sana seperti yang dijelaskan.
- Ubah tabel `[arrangement]` di file konfigurasi secara manual hanya saat RoamKey tidak berjalan. Perubahan yang dibuat saat RoamKey berjalan tidak berlaku dan ditimpa saat RoamKey menyimpan susunan berikutnya. Lihat [File konfigurasi](/docs/configuration/).
