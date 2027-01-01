---
title: "Komputer tidak saling menemukan atau tidak terhubung: apa yang perlu diperiksa"
description: "Apa yang perlu diperiksa, berurutan, saat RoamKey tidak menemukan komputer atau tidak terhubung ke komputer itu: kartu di komputer utama, jaringan, firewall, alamat IP."
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Judul panduan ini di samping logo RoamKey
topic: t002
product: 0.19.5
related: [docs/adding-a-computer, docs/who-may-control, docs/installation]
---

Periksa hal-hal ini secara berurutan: RoamKey terbuka di setiap komputer dan tepat satu di antaranya adalah komputer utama; Anda sudah menyeret komputer baru ke susunan; semua komputer berada di jaringan lokal yang sama; firewall mengizinkan RoamKey lewat di port 4252. Jika jaringan mencegah perangkat saling melihat, tambahkan komputer lewat alamat IP-nya.

![Empat hal yang diperiksa satu per satu: RoamKey terbuka, komputer sudah ditambahkan, keduanya berada di jaringan yang sama, dan firewall membiarkan RoamKey lewat](/media/check-connection.webp)

## Baca apa yang tertulis di jendela

Teks di jendela RoamKey biasanya memberi tahu langkah mana yang terlewat.

| Yang Anda lihat | Artinya |
| --- | --- |
| "Menunggu komputer utama…" | Belum ada komputer utama yang terhubung ke komputer ini. Sering kali tidak ada komputer yang menjadi komputer utama, atau komputer ini tidak dapat melihatnya. Langkah 1 dan 3. |
| "Tidak ada komputer lain yang ditemukan", di komputer utama | Penemuan tidak menemukan apa pun. Langkah 1 dan 3. |
| "Menunggu ditambahkan", di komputer utama | Komputer sudah ditemukan. Langkah 2. |
| "Menunggu komputer utama terhubung" | Sering kali ada kartu yang menunggu di komputer utama. Langkah 2. |
| Ubin abu-abu bertuliskan "Offline" | Komputer dikenal tetapi tidak dapat dijangkau sekarang. Langkah 3 dan 4. |
| "Komputer utama sedang offline" | Komputer utama ditutup, masuk mode tidur, atau meninggalkan jaringan. Lihat bagian terakhir. |

## Langkah 1: RoamKey terbuka, dan satu komputer adalah komputer utama

1. Buka RoamKey di setiap komputer. Menutup jendelanya tidak menutup RoamKey: di macOS RoamKey tetap ada di bilah menu, dan di Windows di area notifikasi.
2. Di komputer yang terpasang keyboard dan mouse, klik **Jadikan ini komputer utama**.
3. Pastikan tidak ada komputer lain yang menjadi komputer utama, karena komputer utama tidak pernah bergabung dengan komputer utama lain. Di komputer yang tidak sengaja menjadi komputer utama, klik **Berhenti jadi komputer utama**.
4. Di komputer utama, klik **Temukan**. Pencarian berakhir paling lama setelah 15 detik lalu menyebutkan apa yang ditemukannya.
5. Gunakan RoamKey versi yang sama di semua komputer.

![Jendela RoamKey sebelum ada yang terhubung: nama dan alamat komputer, serta tombol “Jadikan ini komputer utama”](/media/window-home.en.webp)

## Langkah 2: Tambahkan komputer di komputer utama

Komputer utama tidak terhubung ke komputer baru dengan sendirinya. Komputer itu menunggu sebagai kartu di bawah **Komputer yang menunggu ditambahkan**. Seret kartunya ke susunan di atasnya. Sampai Anda melakukannya, komputer itu tidak terhubung.

![Jendela komputer utama dengan satu komputer yang terhubung di kanvas, dan di bawahnya kartu dua komputer baru yang menunggu ditambahkan](/media/window-allow.en.webp)

- Kartu tidak memberi notifikasi. Jika jendela komputer utama tertutup, buka dan lihat.
- Jika Anda menutup kartunya (**Jangan tambahkan**), atau memilih **Hapus** pada sebuah ubin, komputer itu tidak kembali sendiri. Klik **Temukan**; kartunya muncul lagi, dan Anda dapat menyeretnya masuk.

Sisi lain juga dapat bertanya. Komputer yang sudah menjadi milik komputer utama lain, atau yang mengaktifkan **Tanya sebelum bergabung dengan komputer utama**, menampilkan pertanyaan dengan **Gabung** dan **Jangan gabung**. Jawab di komputer itu; sampai saat itu komputer tersebut belum memiliki kartu di komputer utama. Komputer yang Anda tekan **Putuskan** menunggu sampai Anda mengklik "Hubungkan ulang ke" dan nama komputer utama di layar utamanya. Aturannya ada di [Siapa yang boleh mengendalikan komputer](/docs/who-may-control/).

## Langkah 3: Semua komputer berada di jaringan yang sama

Penemuan otomatis bekerja di dalam satu jaringan lokal.

- Pastikan semua komputer berada di jaringan yang sama.
- Sebagian jaringan mencegah perangkat saling melihat, misalnya sebagian Wi-Fi tamu. Penemuan tidak dapat bekerja di sana. Lanjut ke langkah 5.
- Penemuan memakai mDNS, yaitu salah satu bentuk multicast. Di **Pengaturan**, di bawah Penemuan jaringan, **Penemuan mDNS** harus aktif, di setiap komputer. Jika ada sesuatu di jaringan yang memblokir multicast, lanjut ke langkah 5.

![Jendela komputer utama saat pencarian tidak menemukan komputer lain, berisi hal-hal yang perlu diperiksa dan tautan untuk menambahkan komputer lewat alamat IP](/media/window-not-found.en.webp)

## Langkah 4: Firewall mengizinkan RoamKey lewat

RoamKey memakai port UDP 4252 untuk keyboard dan mouse, kecuali Anda memilih port lain di Pengaturan. Menyalin file dan teks panjang memakai nomor port yang sama lewat TCP.

- **Windows.** Saat RoamKey dimulai dan Windows Firewall belum memiliki aturan untuknya, RoamKey meminta konfirmasi administrator satu kali dan menambahkan aturan itu. Jika Anda menolak, RoamKey tidak bertanya lagi. Buka command prompt sebagai administrator dan jalankan `roamkey firewall`.
- **Linux.** Jalankan `sudo roamkey firewall`. Dengan ufw atau firewalld, perintah itu menambahkan aturannya sendiri; dengan nftables atau iptables, perintah itu hanya mencetak perintahnya, dan Anda menjalankannya sendiri. Perintah itu hanya membuka UDP. Untuk teks panjang, izinkan juga nomor port yang sama lewat TCP secara manual.
- **Firewall lain.** Pastikan port UDP 4252, atau port yang Anda pilih, terbuka di sana, dan nomor port yang sama lewat TCP untuk menyalin file dan teks panjang.

## Langkah 5: Tambahkan komputer lewat alamat IP

Jika penemuan tidak dapat menemukan komputer, Anda dapat menyebutkannya sendiri. Setiap komputer menampilkan namanya dan alamatnya di jaringan lokal di jendela RoamKey yang pertama.

1. Di komputer utama, buka **Pengaturan**. Di bawah Koneksi keluar, klik **Tambah**. Masukkan nama host atau alamat IP komputer lain, misalnya `192.168.1.20` atau `office-pc.local`, serta port dan sisinya jika diminta.
2. Di komputer lain, buka **Pengaturan**. Di bawah Koneksi masuk, klik **Otorisasi**. Masukkan sidik jari sertifikat komputer utama, yang ditampilkan komputer utama di Pengaturan di bawah Umum.

Komputer yang ditambahkan dengan cara ini muncul di jendela komputer utama seperti yang lain. Ada dua perbedaan: komputer itu terhubung tanpa menunggu sebagai kartu, dan komputer utama tidak memeriksa komputer mana yang menjawab di alamat itu. Gunakan ini hanya di jaringan yang Anda percayai. Detail lebih lanjut ada di [Menambahkan komputer](/docs/adding-a-computer/).

## Setelah mode tidur, mulai ulang, atau pergantian jaringan

- Komputer yang Anda tambahkan tersambung kembali sendiri setelah dimulai ulang atau bangun. RoamKey dimulai di latar belakang saat Anda login, kecuali Anda mematikan **Buka saat login**.
- Saat komputer utama masuk mode tidur atau ditutup, komputer lain menampilkan "Komputer utama sedang offline" dan pulih sendiri saat komputer utama kembali.
- Komputer yang berpindah ke jaringan lain terhubung lagi dengan sendirinya setelah kembali ke jaringan lokal yang sama dengan komputer utama. Di versi 0.19.0, RoamKey kadang harus dimulai ulang untuk ini; hal itu sudah diperbaiki sejak saat itu. Jika masih terjadi, tutup RoamKey di komputer itu lalu buka lagi.

## Saat koneksi terputus ketika Anda mengetik

Putus sebentar tidak membuat tombol hilang atau ganda: RoamKey mengulang setiap penekanan tombol dan klik sampai komputer lain mengonfirmasinya. Jika koneksi terputus lebih dari 5 detik, keyboard dan mouse kembali ke komputer utama, dan sebuah notifikasi menyebutkan berapa penekanan tombol yang tidak sampai. Lihat apa yang ada di komputer lain dan ketik lagi yang kurang. Kedua komputer memerlukan versi dengan fitur ini; lihat [Mengetik lewat koneksi yang buruk](/docs/arranging-computers/#typing-over-a-poor-connection).

## Jika masih tidak berfungsi

RoamKey menulis log di setiap komputer; [Command line](/docs/command-line/) menyebutkan lokasinya. [Buka issue di GitHub](https://github.com/xanto-ai/roamkey/issues) dan sebutkan sistem yang Anda pakai serta apa yang ditampilkan setiap jendela.
