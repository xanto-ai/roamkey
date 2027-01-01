---
title: Cara RoamKey mengenkripsi koneksi
description: Apa yang dienkripsi RoamKey, apa yang diperiksa komputer utama sebelum terhubung, mengapa Anda menambahkan sendiri setiap komputer baru, dan risiko yang tersisa di jaringan yang tidak tepercaya.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Judul halaman tentang enkripsi ini, di samping logo RoamKey dengan latar gelap
product: 0.19.5
order: 9
guide: [encryption, security-of-automatic-joining]
related: [docs/who-may-control, docs/adding-a-computer, docs/clipboard-sync]
---

RoamKey mengenkripsi input keyboard dan mouse dengan DTLS dan file dengan TLS, dan setiap komputer memiliki sertifikatnya sendiri. Setiap koneksi dienkripsi. Komputer yang baru ditemukan tidak menerima apa pun sampai Anda menambahkannya di komputer utama. Pengumuman di jaringan lokal tidak diautentikasi, jadi gunakan RoamKey hanya di jaringan yang Anda percayai.

## Yang dienkripsi

RoamKey memakai implementasi DTLS dari [WebRTC.rs](https://github.com/webrtc-rs/webrtc). Saat ini belum ada mitigasi terhadap serangan side-channel berbasis waktu.

Komputer yang bergabung dengan komputer utama secara otomatis dilindungi persis seperti komputer yang Anda otorisasi secara manual: enkripsi DTLS yang sama untuk keyboard, mouse, dan teks papan klip pendek, dan TLS yang sama untuk file dan teks yang lebih panjang. Bergabung hanya menentukan sidik jari mana yang ditulis ke daftar yang diotorisasi. Pengaturan enkripsinya sama.

![Ketikan dan isi papan klip berpindah antara komputer utama dan komputer lain lewat koneksi terenkripsi di dalam jaringan lokal; tidak ada jalur yang menuju cloud di luar](/media/local-only.webp)

Saat komputer utama terhubung ke komputer yang bergabung dengannya, komputer utama memeriksa bahwa sidik jari sertifikat komputer itu sama dengan yang diumumkan komputer itu. Jika tidak cocok, koneksi ditutup, ubin menampilkan Offline, dan peringatan dicatat di log. Koneksi tanpa sidik jari yang tercatat, yaitu yang ditambahkan lewat alamat IP, tidak diperiksa.

## Mengapa Anda menambahkan sendiri setiap komputer baru

Komputer utama tidak terhubung ke komputer baru dengan sendirinya. Komputer yang mengumumkan "Saya milik Anda" hanya ditampilkan sebagai kartu di bawah **Komputer yang menunggu ditambahkan** sampai Anda menyeretnya ke susunan, atau memilih **Tambahkan** di menunya. Sebelum itu komputer utama tidak terhubung dengannya, tidak memberinya sisi, tidak mengirimkan input keyboard atau mouse, teks papan klip, atau pemberitahuan file kepadanya, dan tidak membiarkannya mengubah papan klip komputer utama. Ini adalah perlindungan utama terhadap perangkat yang hanya mengaku milik komputer utama.

Menambahkan komputer berarti persetujuan untuk berbagi. Komputer yang Anda tambahkan terhubung seketika dan berbagi teks papan klip serta file sesuai sakelar yang biasa sejak saat pertama; komputer utama tidak menunggu kursor masuk ke sana. Hal ini diingat di konfigurasi komputer utama (`entered = true`). Penerusan keyboard dan mouse, serta penyeretan file antar-Mac, tidak terpengaruh.

**Jangan tambahkan**, seperti **Hapus**, disimpan di konfigurasi, jadi kartu tetap tidak muncul setelah dimulai ulang. **Temukan** atau menjadi komputer utama lagi memunculkannya kembali. Jendela komputer utama tidak memberi notifikasi saat tidak tampil, jadi kartu yang menunggu bisa tidak terlihat. Langkah-langkahnya ada di [Menambahkan komputer](/docs/adding-a-computer/).

![Jendela komputer utama dengan satu komputer yang terhubung di kanvas, dan di bawahnya kartu dua komputer baru yang menunggu ditambahkan](/media/window-allow.en.webp)

## Cara komputer memutuskan untuk bergabung

- Komputer yang sudah menjadi milik sebuah komputer utama tidak pernah membiarkan komputer utama lain mengendalikannya tanpa jawaban Anda di komputer itu.
- Komputer yang bukan milik komputer utama mana pun bergabung sendiri hanya jika ia telah melihat tepat satu komputer utama sejak RoamKey dimulai. Komputer itu mengingat setiap komputer utama yang dilihatnya selama satu sesi (hingga 32; selebihnya dihitung sebagai telah melihat beberapa). Setelah melihat dua atau lebih, komputer itu bertanya, meskipun hanya satu yang tersisa: pertanyaan dengan **Gabung** dan **Jangan gabung** jika ada satu komputer utama di jaringan, daftar untuk dipilih jika ada beberapa.
- Ingatan ini dihapus saat RoamKey dimulai ulang. Menekan **Gabung** atau **Hubungkan ulang** sendiri tidak pernah diblokir olehnya.

Semua situasi tercantum di [Siapa yang boleh mengendalikan komputer](/docs/who-may-control/).

## Pengumuman tidak diautentikasi

Pengumuman di jaringan lokal tidak diautentikasi, jadi RoamKey tidak memercayainya begitu saja. Jika beberapa pengumuman mengklaim sidik jari sertifikat yang sama dan saling bertentangan, komputer utama memperlakukan komputer itu sebagai dipersengketakan. Sampai pengumuman itu sepakat lagi, komputer utama tidak membuat koneksi untuknya, tidak menonaktifkannya, tidak mengubah alamatnya, dan tidak mengambil alih koneksi lama berdasarkan pengumuman tersebut. Sebuah komputer ditampilkan offline hanya setelah setiap pengumuman yang mengklaim sidik jarinya menghilang.

Ini hanya melindungi dari gangguan yang ceroboh. Perangkat yang menyalin persis pengumuman komputer lain, atau menariknya atas nama komputer itu, tetap dapat membuatnya tampil offline, dinonaktifkan, atau tidak dapat dijangkau di komputer utama. Dengan cara itu perangkat tersebut tidak dapat mengambil alih kendali apa pun, karena komputer utama tetap memeriksa sidik jari sertifikat saat terhubung.

## Koneksi dari versi sebelumnya

Koneksi yang dibuat komputer utama secara otomatis pada versi yang belum bertanya tentang komputer baru diperlakukan sebagai sudah diizinkan dan tidak bertanya. Koneksi itu mengikuti aturan lama: komputer seperti itu tidak menerima teks papan klip atau file sampai Anda pernah menggerakkan kursor ke sana satu kali, dengan koneksi aktif dan handshake versinya selesai. Perpindahan pertama ke sana membuka kedua arah, dan komputer utama mengirimkan sekali teks papan klip yang terakhir dicatatnya.

Komputer yang Anda tambahkan lewat alamat IP, dan koneksi lama yang diambil alih komputer utama saat komputer itu mengumumkan dirinya, tidak ditahan. Aturan ini diberlakukan oleh komputer utama; komputer yang dikendalikan tidak memeriksanya.

## Mengganti komputer utama

Serah terima peran komputer utama diumumkan oleh komputer utama yang lama lewat koneksi terenkripsinya, dan hanya kepada komputer miliknya. Komputer yang dikendalikan hanya mengikuti komputer utama baru yang ada di susunan yang disimpannya, dan tidak setelah Anda menekan **Putuskan**. Komputer yang ada di susunan yang diserahterimakan dianggap sudah ditambahkan di komputer utama yang baru. Komputer yang muncul kemudian tetap harus ditambahkan, begitu pula setiap komputer setelah **Putuskan** yang diikuti **Jadikan ini komputer utama**. Lihat [Jadikan komputer lain sebagai komputer utama](/docs/changing-the-host/).

## Wallpaper dan daftar yang diotorisasi

Wallpaper sebuah komputer keluar dalam dua bentuk. 40 warna rata-rata di pengumuman jaringannya dapat dibaca perangkat mana pun di jaringan lokal. Versi tajam yang diperkecil (sisi terpanjang 640 piksel) hanya dikirim lewat koneksi terenkripsi ke komputer utama yang terhubung dengan komputer ini, dan tetap di memori. Detailnya ada di [Menyusun komputer Anda](/docs/arranging-computers/#wallpaper-on-the-tiles).

Menghapus komputer dari daftar yang diotorisasi, di **Pengaturan** (Koneksi masuk) atau dengan mengedit file konfigurasi, langsung menutup koneksi terbuka komputer itu ke komputer ini dan menghentikan transfer file yang sedang berjalan.

## Risiko yang diketahui

Penggabungan bersifat otomatis di sisi yang dikendalikan, dan penemuan bergantung pada pengumuman yang dapat dikirim perangkat mana pun di jaringan lokal. RoamKey membatasi apa yang dapat dilakukan perangkat seperti itu, tetapi tidak menghilangkan risikonya.

- **Di komputer utama.** Komputer utama tetap memercayai pengumuman yang berbunyi "Saya milik Anda", jadi perangkat yang tidak tepercaya dapat muncul di bagian **Komputer yang menunggu ditambahkan**. Sampai Anda menambahkannya, perangkat itu tidak mendapat apa pun. Risiko yang tersisa adalah Anda menambahkan penipu. Nama dan alamat di kartu dapat dipalsukan: penipu dapat memakai nama yang sama dengan salah satu komputer Anda. Sidik jari sertifikat tidak dapat dipalsukan, tetapi kartu tidak menampilkannya. Setelah ditambahkan, perangkat itu diperlakukan seperti komputer yang dikendalikan mana pun: menerima input keyboard dan mouse Anda dan langsung berbagi papan klip dan file, dan dapat membuat kursor Anda tersangkut di sana sampai Anda menekan kombinasi tombol pelepasan atau mendorong kembali. Tambahkan hanya komputer yang Anda kenali.
- **Koneksi yang melewatkan langkah ini.** Koneksi yang ditambahkan lewat alamat IP di versi sebelumnya tidak menunggu ditambahkan. Begitu pula koneksi manual lama yang diambil alih penemuan saat komputer itu pertama kali mengumumkan dirinya, dan koneksi yang dibuat komputer utama pada versi yang belum bertanya tentang komputer baru. Komputer yang sebelumnya diikuti komputer ini sebagai komputer utamanya adalah kasus tersendiri; lihat [Komputer yang tidak ditanyakan](/docs/adding-a-computer/#computers-that-are-not-asked-about).
- **Di komputer yang bukan milik komputer utama mana pun.** Komputer yang belum pernah bergabung dengan komputer utama bergabung dengan satu-satunya komputer utama yang dilihatnya setelah dimulai. Jika komputer utama milik penyerang muncul lebih dulu, atau komputer utama yang asli dicegah muncul, komputer itu bergabung dengan komputer utama penyerang. Melihat dua atau lebih komputer utama membuatnya bertanya, tetapi itu hanya melindungi jika Anda memperhatikan pertanyaannya. Aktifkan **Tanya sebelum bergabung dengan komputer utama** (**Pengaturan**, Koneksi masuk) di komputer itu untuk menutup celah ini.
- **Di jaringan yang tidak tepercaya**, seperti Wi-Fi tamu atau jaringan publik. Pemeriksaan di atas mengurangi kerusakan; pemeriksaan itu tidak membuat jaringan seperti ini aman. Perangkat tetap dapat mengganggu penemuan, misalnya dengan membuat komputer tampak offline atau membanjiri bagian **Komputer yang menunggu ditambahkan** dengan kartu. Ini adalah denial of service, bukan pengambilalihan kendali. Gunakan RoamKey hanya di jaringan yang Anda percayai. Jika tidak bisa, aktifkan **Tanya sebelum bergabung dengan komputer utama**, tutup kartu komputer yang tidak Anda kenali (**Jangan tambahkan**), dan hapus komputer di **Pengaturan** (Koneksi keluar) jika sempat ditambahkan karena kekeliruan.

Penghapusan tidak permanen. Artinya, komputer itu tidak lagi ditambahkan. Komputer utama melupakan bahwa Anda menghapus sebuah komputer saat Anda menekan **Temukan** atau menjadikan komputer ini komputer utama lagi; memulai ulang tidak memunculkannya kembali. Jika saat itu perangkat tersebut masih mengumumkan bahwa ia milik Anda, perangkat itu muncul lagi di bawah **Komputer yang menunggu ditambahkan** dan harus ditambahkan lagi.
