---
title: Menambahkan komputer lewat Izinkan, Temukan, atau alamat IP
description: Cara komputer baru masuk ke komputer utama. Fungsi Izinkan dan Abaikan, kapan menekan Temukan, dan cara menambahkan komputer lewat alamat IP jika tidak ditemukan.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Judul halaman tentang menambahkan komputer ini, di samping logo RoamKey dengan latar gelap
product: 0.19.0
order: 2
guide: [allowing-a-new-computer, discover, adding-a-computer-by-ip-address]
related: [docs/who-may-control, docs/arranging-computers, docs/encryption]
---

Komputer baru muncul di komputer utama di bawah **Komputer baru ditemukan**. Klik **Izinkan** untuk menghubungkannya, atau **Abaikan** untuk tidak menyertakannya. Jika sebuah komputer tidak muncul, tekan **Temukan** untuk mencari lagi. Jika penemuan otomatis tidak menemukannya, tambahkan lewat alamat IP-nya di **Pengaturan**.

![Mengklik “Jadikan ini komputer utama”, lalu “Izinkan” pada dua komputer yang ditemukan, yang kemudian tampil sebagai ubin terhubung](/media/setup.en.webp)

## Mengizinkan atau mengabaikan komputer baru

Komputer yang belum pernah diizinkan di komputer utama ini dan mengumumkan "Saya milik Anda" tidak dihubungkan. Komputer itu tercantum di bagian **Komputer baru ditemukan** pada jendela komputer utama. Bagian itu menjelaskan: "Setelah diizinkan, komputer tersebut menerima input keyboard dan mouse Anda serta berbagi papan klip dan file dengan komputer ini. Izinkan hanya komputer yang Anda kenali." Setiap baris menampilkan nama dan alamat komputer, serta dua tombol.

- **Izinkan** langsung menghubungkan ke komputer itu, menempatkannya di kanvas, dan mengingatnya. Catatannya adalah koneksi itu sendiri di konfigurasi komputer utama. Saat komputer itu dimulai ulang atau berganti alamat, atau saat Anda berhenti menjadi komputer utama lalu menjadi komputer utama lagi, komputer itu tersambung kembali tanpa bertanya. Papan klip dan file dibagikan sesuai sakelar yang biasa sejak komputer itu terhubung (lihat [Pengaturan berbagi bawaan](/docs/configuration/#sharing-defaults)); Anda tidak perlu menggerakkan kursor ke sana terlebih dahulu. Apa pun yang Anda salin sebelum menekan **Izinkan** tidak dikirim sesudahnya; salin lagi. Letak ubin dijelaskan di [Menyusun komputer Anda](/docs/arranging-computers/).
- **Abaikan** tidak menghubungkan dan menghapus permintaan. Komputer yang Anda abaikan tetap diam, bahkan jika ia offline lalu kembali atau berganti alamat, sampai Anda menekan **Temukan** atau menjadikan komputer ini komputer utama lagi. Pilihan ini disimpan di konfigurasi, jadi tetap berlaku setelah RoamKey dimulai ulang.

Beberapa komputer dapat menunggu sekaligus, dan masing-masing diizinkan atau diabaikan secara terpisah. Tidak ada padanan **Izinkan** dan **Abaikan** di command line.

![Jendela komputer utama dengan satu komputer yang terhubung dan dua komputer baru di daftar bawahnya, masing-masing dengan tombol “Abaikan” dan “Izinkan”](/media/window-allow.en.webp)

## Sebelum Anda mengklik Izinkan

Sebelum Anda menekan **Izinkan**, komputer utama tidak terhubung ke komputer itu dan tidak memberinya tempat di kanvas. Komputer utama tidak mengirimkan input keyboard atau mouse, teks papan klip, maupun pemberitahuan file kepadanya, dan mengabaikan setiap perubahan papan klip yang dicoba komputer itu.

Permintaan tetap ada sampai Anda bertindak; tidak ada batas waktu. Permintaan hilang saat komputer meninggalkan jaringan (sekitar sepuluh detik setelah pengumumannya berhenti) dan muncul lagi jika komputer itu masih menunggu. Jendela komputer utama yang tidak sedang tampil tidak memunculkan permintaan dan tidak mengirim notifikasi; permintaan sudah ada saat Anda membuka jendela. Berhenti menjadi komputer utama menghapus semua permintaan. Komputer yang Anda abaikan tetap diabaikan sampai **Temukan** berikutnya.

Di komputer yang akan diizinkan, yang sudah bergabung dengan komputer utama ini, jendela menampilkan "Menunggu komputer utama terhubung". Di bawahnya ada satu baris dengan nama komputer utama di antara tanda kutip: "Jika “…” menampilkan permintaan, klik “Izinkan” di sana". Teks yang sama juga tampil saat komputer utama belum menghubungi, jadi tidak selalu berarti ada permintaan yang menunggu.

![Jendela komputer yang telah bergabung dengan komputer utama dan menunggu sampai “Izinkan” diklik di sana](/media/window-member-waiting.en.webp)

## Komputer yang tidak ditanyakan

Komputer yang dihubungi komputer utama ini pada versi sebelum **Izinkan** ada, dan komputer yang Anda tambahkan lewat alamat IP, tidak ditanyakan. Lihat [Cara RoamKey mengenkripsi koneksi](/docs/encryption/#known-risks).

**Izinkan** melindungi dari komputer yang belum pernah dipercaya komputer utama. Fitur ini tidak menarik kembali kepercayaan yang sudah diberikan komputer ini sebelumnya. Komputer yang pernah menjadi komputer utama bagi komputer ini tetap berada di daftar komputer yang diotorisasi (**Pengaturan**, Koneksi masuk) sampai Anda memutuskan koneksi darinya atau bergabung dengan komputer utama lain. Menjadikan komputer ini komputer utama tidak menghapusnya, sehingga komputer utama lama itu tetap dapat terhubung masuk tanpa **Izinkan**. Hapus dari daftar itu jika ia tidak boleh lagi terhubung.

## Menarik kembali Izinkan

Pilih **Hapus** pada ubin komputer itu, atau hapus komputer di **Pengaturan** di bawah Koneksi keluar. Komputer itu akan ditanyakan lagi setelah **Temukan** berikutnya, atau saat komputer ini menjadi komputer utama lagi.

## Mencari lagi dengan Temukan

**Temukan** mencari lagi dan menampilkan "Mencari komputer di sekitar…". Pencarian berakhir setelah 15 detik, atau lebih awal jika komputer baru sudah ditemukan dan tidak ada yang baru muncul selama 4 detik. Setelah itu tampil salah satu hasil berikut:

- "Ditemukan N komputer", atau "Tidak ada komputer baru di sekitar". Yang kedua tidak ditampilkan selama masih ada komputer yang menunggu **Izinkan** Anda, jadi tidak pernah berdampingan dengan permintaan mereka.
- "Ditemukan N komputer baru yang menunggu izin Anda" jika semua komputer baru menunggu **Izinkan** Anda, atau "Ditemukan N komputer baru, M di antaranya menunggu izin Anda" jika hanya sebagian yang menunggu. Setelah Anda mengizinkan atau mengabaikan semuanya, baris berubah menjadi "Ditemukan N komputer".

Komputer yang sudah ada di jendela tetap pada posisi dan koneksinya. Komputer yang Anda hapus dari kanvas atau Anda hapus di **Pengaturan** tidak dibuat lagi dengan sendirinya. Komputer itu kembali saat Anda menekan **Temukan** berikutnya atau menjadikan komputer ini komputer utama, dan harus diizinkan lagi. Menekan **Temukan** juga memunculkan kembali permintaan untuk komputer yang Anda abaikan.

Jika Anda menekan tombol dan tidak ada yang terjadi dalam lima detik, tombol dapat diklik lagi agar Anda dapat mengulangi pilihan.

## Jika tidak ada komputer yang ditemukan

RoamKey menampilkan "Tidak ada komputer lain yang ditemukan" dengan tiga hal untuk diperiksa:

- Pastikan komputer tersebut berada di jaringan yang sama dengan komputer ini.
- Pastikan RoamKey terbuka di komputer tersebut.
- Anda juga dapat menambahkan komputer lewat alamat IP.

![Jendela komputer utama saat pencarian tidak menemukan komputer lain, berisi hal-hal yang perlu diperiksa dan tautan untuk menambahkan komputer lewat alamat IP](/media/window-not-found.en.webp)

Periksa juga bahwa **Penemuan mDNS** aktif di **Pengaturan** (Penemuan jaringan) di setiap komputer, dan bahwa tidak ada yang memblokir multicast di jaringan lokal. Firewall setiap komputer juga harus mengizinkan RoamKey; lihat [Firewall dan port](/docs/command-line/#firewall-and-ports).

## Menambahkan komputer lewat alamat IP

Ini adalah cadangan saat penemuan otomatis tidak dapat menemukan komputer. Ini adalah prosedur manual dari versi sebelumnya.

1. Di komputer utama, buka **Pengaturan**, lalu di bawah Koneksi keluar tekan **Tambah**. Masukkan nama host atau alamat IP komputer lain (serta port dan sisinya jika diminta).
2. Di komputer lain, buka **Pengaturan**, lalu di bawah Koneksi masuk tekan **Otorisasi**. Masukkan sidik jari sertifikat komputer utama, yang ditampilkan komputer utama di bawah Umum.

Koneksi yang ditambahkan dengan cara ini tidak memiliki sidik jari yang tercatat, jadi komputer utama tidak memeriksa komputer mana yang menjawab; perilakunya sama seperti di versi sebelumnya. Komputer itu muncul di jendela komputer utama seperti komputer lain.
