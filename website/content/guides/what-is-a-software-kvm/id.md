---
title: Apa itu software KVM, dan apa bedanya dengan KVM switch?
description: Software KVM membagikan satu keyboard dan mouse antarkomputer lewat jaringan lokal. Apa bedanya dengan KVM switch perangkat keras, dan apa yang tidak dapat dilakukannya.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Judul panduan ini di samping logo RoamKey
topic: t001
product: 0.19.5
related: [compare/software-kvm-overview, docs/getting-started, guides/share-keyboard-and-mouse-between-mac-and-windows]
---

Software KVM adalah program yang membuat satu keyboard dan mouse dapat dipakai di beberapa komputer lewat jaringan lokal. Setiap komputer tetap memiliki layarnya sendiri, dan kursor berpindah dari satu ke yang berikutnya di tepi layar. KVM switch perangkat keras adalah kotak berkabel yang mengalihkan keyboard, mouse, dan monitor sekaligus.

## Arti huruf-hurufnya

KVM adalah singkatan dari keyboard, video, dan mouse. KVM switch perangkat keras biasanya berupa kotak di atas meja. Satu keyboard, satu mouse, dan satu monitor dicolokkan ke kotak itu, dan kabel mengarah dari kotak ke setiap komputer. Tombol di kotak, atau kombinasi tombol, memilih komputer yang tersambung ke ketiganya pada saat itu. Komputer-komputer itu tidak saling mengetahui, dan biasanya tidak perlu ada program yang diinstal di dalamnya.

![Dengan sakelar KVM, satu tekanan tombol membawa komputer lain ke layar bersama; dengan KVM perangkat lunak, kedua komputer tetap memakai layarnya sendiri dan kursor melintasi sisi di antara keduanya](/media/switch-box.webp)

Software KVM meminjam namanya tetapi hanya menangani dua dari tiga huruf. Software KVM membagikan keyboard dan mouse. Software KVM tidak membawa sinyal video.

## Cara kerja software KVM

RoamKey adalah software KVM, jadi dipakai sebagai contoh di sini.

1. RoamKey terinstal dan terbuka di setiap komputer.
2. Satu komputer adalah komputer utama: yang terpasang keyboard dan mouse.
3. Komputer utama membaca apa yang Anda ketik dan cara Anda menggerakkan mouse. Selama kursor berada di komputer lain, komputer utama mengirim input ini ke komputer itu lewat jaringan lokal, dan RoamKey di sana memutarnya ulang.
4. Anda memberi tahu komputer utama letak komputer di meja Anda dengan menyusun ubin di jendelanya. Di tempat dua ubin berbagi tepi, kursor menyeberang dari satu layar ke layar lain.

![Kursor keluar dari Mac di tengah, masuk ke komputer Windows di kanan tempat teks diketik, lalu terus bergerak sampai ke MacBook di kiri, semuanya dengan satu keyboard dan mouse](/media/hero.en.webp)

Tidak ada yang dialihkan. Semua layar tetap menyala, dan keyboard mengikuti kursor. Langkahnya ada di [Memulai](/docs/getting-started/).

## Perbedaannya berdampingan

| | KVM switch perangkat keras | Software KVM seperti RoamKey |
| --- | --- | --- |
| Yang Anda perlukan | Sebuah kotak, dan satu set kabel untuk setiap komputer | Program di setiap komputer, dan satu jaringan lokal |
| Layar | Biasanya satu monitor menampilkan satu komputer pada satu waktu | Setiap komputer memiliki layarnya sendiri, dan semuanya terlihat bersamaan |
| Berpindah komputer | Tekan tombol atau kombinasi tombol | Gerakkan kursor melewati tepi layar |
| Teks dan file | Biasanya tidak dioper antarkomputer | Teks papan klip dibagikan; file dapat disalin antara macOS dan Windows |
| Sebelum sistem dimulai | Biasanya berfungsi, karena komputer melihat keyboard biasa | Tidak berfungsi, karena programnya belum berjalan |
| Jaringan | Biasanya tidak diperlukan | Semua komputer harus berada di jaringan lokal yang sama |

## Yang tidak dapat dilakukan software KVM

- **Tidak mengalihkan video.** Setiap komputer memerlukan layarnya sendiri. Jika Anda ingin satu monitor untuk dua komputer, switch perangkat keras, atau tombol input monitor, yang harus menangani bagian itu.
- **Setiap komputer harus berjalan.** RoamKey dimulai saat Anda login ke komputer. Saat komputer sedang dimulai, di pengaturan firmware, atau sebelum ada yang login setelah dimulai ulang, RoamKey tidak berjalan di sana. Untuk saat-saat itu Anda memerlukan keyboard yang terpasang ke komputer tersebut.
- **Memerlukan jaringan.** Komputer harus berada di jaringan lokal yang sama. RoamKey tidak berfungsi lewat internet, dan tidak ada server di antaranya. Seberapa lancar kursor terasa bergantung pada jaringan Anda.
- **Bergantung pada komputer utama.** Jika komputer utama ditutup atau masuk mode tidur, komputer lain menampilkan **Komputer utama sedang offline** dan pulih sendiri saat komputer utama kembali. Keyboard dan mouse setiap komputer tetap berfungsi di komputer itu.
- **Mendukung sebagian sistem, tidak semua.** RoamKey berjalan di macOS, Windows, dan Linux, dengan batasan di Linux. Tabelnya ada di [Dukungan sistem operasi](/docs/os-support/). Switch perangkat keras biasanya tidak bergantung pada sistem yang dijalankan komputer.

## Yang ditambahkan software KVM

Karena komputer saling berkomunikasi, software KVM dapat melakukan hal yang biasanya tidak dapat dilakukan kotak berkabel.

- Teks yang Anda salin di satu komputer dapat ditempel di komputer lain. Di RoamKey ini adalah teks biasa, hingga 100 MiB per salinan. Lihat [Sinkronisasi papan klip](/docs/clipboard-sync/).
- File dan folder dapat disalin di satu komputer dan ditempel di komputer lain. Di RoamKey ini berfungsi di macOS dan Windows; Linux belum mendukungnya. Lihat [Menyalin file](/docs/copying-files/).
- Tata letak mengikuti meja Anda: jumlah komputer bebas, di sisi mana pun. Lihat [Menyusun komputer](/docs/arranging-computers/).
- RoamKey gratis dan open source, dan koneksi antarkomputer dienkripsi.

## Mana yang cocok

Pilih KVM switch perangkat keras jika komputer berbagi satu monitor, jika Anda memerlukan keyboard sebelum sistem dimulai, atau jika komputer mungkin tidak berada di jaringan yang sama atau mungkin tidak boleh dipasangi program tambahan.

Pilih software KVM jika setiap komputer memiliki layarnya sendiri, misalnya komputer desktop di samping laptop, dan Anda menginginkan satu keyboard dan mouse, papan klip bersama, dan tanpa kabel tambahan.

## Langkah berikutnya

- [Unduh RoamKey](/download/) dan ikuti [Memulai](/docs/getting-started/).
- Untuk Mac dan komputer Windows, lihat [panduan langkah demi langkah](/guides/share-keyboard-and-mouse-between-mac-and-windows/).
- Ada beberapa software KVM. [Ringkasannya](/compare/software-kvm-overview/) menyandingkannya, dengan sumber untuk setiap fakta.
