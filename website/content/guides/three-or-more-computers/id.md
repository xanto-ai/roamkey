---
title: Cara memakai satu keyboard dan mouse dengan tiga komputer atau lebih
description: Cara menyusun tiga komputer atau lebih di RoamKey, berderet atau dalam kisi, apa yang terjadi di tepi tanpa tetangga, dan cara mengganti komputer utama nanti.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Judul panduan ini di samping logo RoamKey
topic: t006
product: 0.19.5
related: [docs/arranging-computers, docs/changing-the-host, guides/computers-cannot-connect]
---

Jadikan satu komputer sebagai komputer utama dan seret setiap komputer lainnya ke susunan. Setiap komputer menjadi ubin pada kisi, dan Anda menempatkan ubin agar sesuai dengan meja Anda. Kursor menyeberang di mana pun dua ubin berbagi tepi, dan dapat melintasi beberapa komputer berturut-turut. Tidak ada batas jumlahnya.

## Menambahkan komputer

1. Buka RoamKey di setiap komputer.
2. Di komputer dengan keyboard dan mouse, klik **Jadikan ini komputer utama**.
3. Yang lain muncul sebagai kartu di bawah **Komputer yang menunggu ditambahkan**. Seret setiap komputer yang Anda kenali ke susunan dan lepaskan di tempat yang sesuai dengan letaknya di meja Anda. Garis putus-putus menunjukkan tempat komputer akan mendarat; tempat ini juga bisa di antara dua komputer.

Jika Anda memilih **Tambahkan** di menu sebuah kartu, komputer itu mendapat sel kosong terdekat dari komputer utama. Yang pertama ditambahkan dengan cara ini mendarat di kanan komputer utama, yang kedua di kiri, yang ketiga di bawah, dan yang keempat di atas. Yang berikutnya mengisi sudut, lalu lingkaran berikutnya. Anda dapat mengubah tata letaknya kapan saja.

![Susunan berkembang dari tiga komputer dalam satu baris menjadi lima, lalu sembilan di sekitar komputer utama, dan kursor mengunjungi semuanya lewat sisi yang mereka bagi bersama](/media/grid-nine.webp)

## Cara kerja kisi

- Kanvas adalah kisi dengan sel-sel yang sama besar, dan setiap komputer menempati satu sel.
- Komputer dengan beberapa monitor adalah satu ubin. Kursor menyeberang di tepi terluar seluruh desktopnya.
- Dua ubin yang berbagi satu tepi bertetangga. Kursor menyeberangi tepi itu pada ketinggian atau lebar yang sesuai.
- Sudut tidak saling terhubung. Kursor mencapai ubin yang berada secara diagonal dari ubin lain hanya lewat ubin-ubin yang berbagi tepi.
- Komputer selalu tetap dalam satu blok yang terhubung. Jika sebuah perpindahan akan membuat satu komputer berdiri sendiri, komputer itu ditarik kembali ke komputer lain.

## Satu baris

Tiga layar berdampingan adalah contoh sederhana: komputer utama di tengah, satu komputer di kiri, satu di kanan.

Komputer utama tidak harus berada di tengah. Dengan komputer utama di kiri, lalu komputer B, lalu komputer C, Anda mencapai C dengan melintasi B: dorong kursor melewati tepi kanan komputer utama lalu melewati tepi kanan B. Kursor kembali lewat jalur yang sama. Di mana pun kursor berada, yang dipakai tetap keyboard dan mouse komputer utama.

![Menyeret ubin sebuah komputer ke sisi lain di kanvas; garis putus-putus menunjukkan tempat ubin akan mendarat](/media/arrange.en.webp)

## Satu kisi

Komputer juga dapat berada di atas dan di bawah. Laptop yang berada di bawah monitor mendapat sel di bawah ubin komputer itu.

![Sembilan komputer dalam kisi di kanvas: komputer utama di tengah dan delapan komputer terhubung di sekelilingnya](/media/window-nine.en.webp)

## Memindahkan ubin

- Seret sebuah ubin lalu lepaskan. Garis putus-putus menunjukkan tempat ubin akan mendarat. Ini juga berlaku untuk ubin komputer utama.
- Jatuhkan sebuah ubin di tengah ubin lain, dan keduanya bertukar tempat.
- Jatuhkan sebuah ubin di antara dua ubin lain, di dekat tepi yang sama-sama mereka miliki, dan ubin itu masuk di antara keduanya. Ubin di satu sisi memberi tempat.
- Atau pilih sebuah ubin lalu tekan tombol panah, atau buka menu pada ubin dan pilih **Pindahkan ke kiri**, **Pindahkan ke kanan**, **Pindahkan ke atas**, atau **Pindahkan ke bawah**. Jika tidak ada tempat kosong ke arah itu, RoamKey menampilkan "Tidak ada ruang di sisi itu".
- Dengan banyak ubin, **Sesuaikan ke jendela** mengubah skala kanvas.

![Sebuah ubin diseret ke antara dua komputer, dan ubin-ubin di satu sisi bergeser memberi tempat untuknya](/media/window-insert.en.webp)

Susunan baru langsung berfungsi dan disimpan. Susunan tetap ada setelah dimulai ulang, dan setelah komputer offline lalu kembali.

Setiap ubin menampilkan wallpaper komputernya. Jika Anda masih ragu mana yang mana, **Identifikasi** di menu sebuah ubin membuat komputer itu menampilkan namanya di layarnya sendiri selama beberapa detik.

## Tepi tanpa tetangga

Tepi yang tidak memiliki ubin di sebelahnya berperilaku seperti tepi layar biasa: kursor berhenti di sana.

Saat komputer di tengah offline, kursor melewatinya dalam garis lurus ke komputer online berikutnya. Komputer yang hanya dapat dicapai dengan memutari komputer offline itu untuk sementara tidak dapat dicapai. Ubinnya menyatakan hal itu.

![Satu komputer offline, dan ubin di belakangnya menyatakan bahwa kursor belum bisa sampai ke sana](/media/window-unreachable.en.webp)

## Papan klip dan file dengan beberapa komputer

Teks papan klip dibagikan dengan setiap komputer yang terhubung, termasuk yang tidak bersebelahan dengan komputer utama. Antara dua komputer yang dikendalikan, teks melewati komputer utama.

File dapat disalin dan ditempel antara Mac dan komputer Windows dengan cara yang sama. Menyeret file memiliki batasan:

- Menyeret file dari satu komputer yang dikendalikan ke komputer lain yang dikendalikan tidak didukung. Salin dan tempel.
- Menyeret file dari komputer utama melewati satu komputer ke komputer yang lebih jauh belum diverifikasi.

## Batasan lain yang perlu diketahui

- Selama tombol mouse ditahan, kursor tidak berpindah dari satu komputer yang dikendalikan ke komputer berikutnya. Lepaskan tombol dan dorong lagi. Seretan file yang dimulai di komputer utama adalah pengecualian.
- Penyusunan beberapa komputer belum diuji di Linux.

## Mengganti komputer utama

Untuk bekerja dari keyboard dan mouse komputer lain, klik **Ambil alih sebagai komputer utama** di jendela RoamKey-nya.

- Susunan tetap. Semua komputer mempertahankan posisinya relatif satu sama lain.
- Komputer lain mengikuti komputer utama yang baru dengan sendirinya, dan Anda tidak perlu menambahkannya lagi. Komputer dengan **Tanya sebelum bergabung dengan komputer utama** yang aktif bertanya lebih dulu, dan komputer yang Anda tekan **Putuskan** tidak ikut.
- Jika komputer utama yang lama offline, tombol dinonaktifkan. Klik **Putuskan**, lalu **Jadikan ini komputer utama**. Ini awal yang baru, dan komputer lain harus ditambahkan lagi.

Detail dan pesan yang mungkin Anda lihat ada di [Mengganti komputer utama](/docs/changing-the-host/).
