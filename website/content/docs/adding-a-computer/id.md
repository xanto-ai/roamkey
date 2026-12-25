---
title: "Menambahkan komputer: seret masuk, pakai Temukan, atau masukkan alamat IP"
description: Cara menyeret komputer baru ke susunan di komputer utama atau tidak menyertakannya, kapan menekan Temukan, dan cara menambahkan komputer lewat alamat IP jika tidak ditemukan.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Judul halaman tentang menambahkan komputer ini, di samping logo RoamKey dengan latar gelap
product: 0.19.2
order: 2
guide: [adding-a-new-computer, discover, adding-a-computer-by-ip-address]
related: [docs/who-may-control, docs/arranging-computers, docs/encryption]
---

Komputer baru muncul di komputer utama sebagai kartu di bawah **Komputer yang menunggu ditambahkan**. Seret kartunya ke susunan untuk menghubungkannya, atau tutup kartunya (**Jangan tambahkan**) untuk tidak menyertakannya. Jika sebuah komputer tidak muncul, tekan **Temukan** untuk mencari lagi. Jika penemuan otomatis tidak menemukannya, tambahkan lewat alamat IP-nya di **Pengaturan**.

![Mengklik “Jadikan ini komputer utama”, lalu menyeret kartu dua komputer ke susunan, tempat keduanya menjadi ubin yang terhubung](/media/setup.en.webp)

## Menyeret komputer baru ke susunan

Komputer yang belum pernah ditambahkan di komputer utama ini dan mengumumkan "Saya milik Anda" tidak dihubungkan. Komputer itu ditampilkan sebagai kartu di bagian **Komputer yang menunggu ditambahkan** pada jendela komputer utama, di bawah kanvas. Kartu tampak seperti ubin: berisi wallpaper komputer, yang diburamkan sampai komputer itu ditambahkan, nama, sistem, dan alamatnya, serta status "Menunggu ditambahkan". Selama Anda belum menyeret masuk komputer pertama, animasi singkat menunjukkan caranya.

![Jendela komputer utama dengan satu komputer yang terhubung di kanvas, dan di bawahnya kartu dua komputer baru yang menunggu ditambahkan](/media/window-allow.en.webp)

Seret kartu ke susunan lalu lepaskan. Garis putus-putus menunjukkan tempat komputer akan mendarat; tempat ini juga bisa di antara dua komputer. Jika Anda menjatuhkannya di atas komputer yang sudah ada di sana, komputer itu masuk ke tempat kosong terdekat dan tidak menggeser yang lain. Jika Anda melepaskannya di luar susunan atau menekan Esc, tidak ada yang ditambahkan dan kartunya tetap ada.

![Sebuah kartu diseret ke tempat kosong di kanvas; garis putus-putus menunjukkan tempat komputer akan mendarat](/media/window-drag-card.en.webp)

Komputer utama langsung terhubung ke komputer itu, menaruhnya di tempat Anda melepaskannya, dan mengingatnya. Catatannya adalah koneksi itu sendiri di konfigurasi komputer utama. Saat komputer itu dimulai ulang atau berganti alamat, atau saat Anda berhenti menjadi komputer utama lalu menjadi komputer utama lagi, komputer itu tersambung kembali tanpa bertanya. Papan klip dan file dibagikan sesuai sakelar yang biasa sejak komputer itu terhubung (lihat [Pengaturan berbagi bawaan](/docs/configuration/#sharing-defaults)); Anda tidak perlu menggerakkan kursor ke sana terlebih dahulu. Apa pun yang Anda salin sebelum menambahkannya tidak dikirim sesudahnya; salin lagi.

Menambahkan komputer berarti komputer itu menerima input keyboard dan mouse Anda serta berbagi papan klip dan file dengan komputer ini. Tambahkan hanya komputer yang Anda kenali.

## Menambahkan lewat menu, atau tidak menyertakannya

Menu sebuah kartu terbuka dengan klik kanan, atau dengan Enter saat kartu dipilih dengan keyboard.

- **Tambahkan** melakukan hal yang sama tanpa menyeret. Komputer itu masuk ke tempat otomatis yang dijelaskan di [Menyusun komputer Anda](/docs/arranging-computers/#where-a-new-computer-lands).
- **Jangan tambahkan** tidak menghubungkan dan menghapus kartunya. Tombol tutup yang muncul di sudut kartu saat kursor berada di atasnya melakukan hal yang sama. Komputer yang Anda tolak tetap diam, bahkan jika ia offline lalu kembali atau berganti alamat, sampai Anda menekan **Temukan** atau menjadikan komputer ini komputer utama lagi. Pilihan ini disimpan di konfigurasi, jadi tetap berlaku setelah RoamKey dimulai ulang.

![Menu yang terbuka pada sebuah kartu dengan pilihan “Tambahkan” dan “Jangan tambahkan”](/media/window-card-menu.en.webp)

Beberapa komputer dapat menunggu sekaligus, dan masing-masing ditambahkan atau ditolak secara terpisah. Tidak ada padanan untuk menambahkan atau menolak di command line.

## Sebelum Anda menambahkannya

Sebelum Anda menambahkannya, komputer utama tidak terhubung ke komputer itu dan tidak memberinya tempat di kanvas. Komputer utama tidak mengirimkan input keyboard atau mouse, teks papan klip, maupun pemberitahuan file kepadanya, dan mengabaikan setiap perubahan papan klip yang dicoba komputer itu.

Kartu tetap ada sampai Anda bertindak; tidak ada batas waktu. Kartu hilang saat komputer meninggalkan jaringan (sekitar sepuluh detik setelah pengumumannya berhenti) dan muncul lagi jika komputer itu masih menunggu. Jendela komputer utama yang tidak sedang tampil tidak muncul dengan sendirinya dan tidak mengirim notifikasi; kartunya sudah ada saat Anda membuka jendela. Berhenti menjadi komputer utama menghapus semua kartu. Komputer yang Anda tolak tetap ditolak sampai **Temukan** berikutnya.

Di komputer yang menunggu ditambahkan, yang sudah bergabung dengan komputer utama ini, jendela menampilkan "Menunggu komputer utama terhubung". Di bawahnya ada satu baris dengan nama komputer utama di antara tanda kutip: "Di “…”, seret komputer ini ke susunan". Teks yang sama juga tampil saat komputer utama belum menghubungi, jadi tidak selalu berarti ada kartu yang menunggu.

![Jendela komputer yang telah bergabung dengan komputer utama dan menunggu diseret ke susunan di sana](/media/window-member-waiting.en.webp)

Komputer yang belum menerima untuk bergabung dengan komputer utama ini, karena pertanyaannya sendiri tentang bergabung masih terbuka, tidak ditampilkan di jendela komputer utama. Kartunya muncul begitu komputer itu menerima.

## Komputer yang tidak ditanyakan

Komputer yang dihubungi komputer utama ini pada versi yang belum bertanya tentang komputer baru, dan komputer yang Anda tambahkan lewat alamat IP, terhubung tanpa kartu seperti itu. Lihat [Cara RoamKey mengenkripsi koneksi](/docs/encryption/#known-risks).

Keharusan menambahkan komputer melindungi dari komputer yang belum pernah dipercaya komputer utama. Hal ini tidak menarik kembali kepercayaan yang sudah diberikan komputer ini sebelumnya. Komputer yang pernah menjadi komputer utama bagi komputer ini tetap berada di daftar komputer yang diotorisasi (**Pengaturan**, Koneksi masuk) sampai Anda memutuskan koneksi darinya atau bergabung dengan komputer utama lain. Menjadikan komputer ini komputer utama tidak menghapusnya, sehingga komputer utama lama itu tetap dapat terhubung masuk tanpa ditambahkan lagi. Hapus dari daftar itu jika ia tidak boleh lagi terhubung.

## Membatalkan penambahan komputer

Pilih **Hapus** pada ubin komputer itu, atau hapus komputer di **Pengaturan** di bawah Koneksi keluar. Komputer itu akan ditanyakan lagi setelah **Temukan** berikutnya, atau saat komputer ini menjadi komputer utama lagi.

## Mencari lagi dengan Temukan

**Temukan** mencari lagi dan menampilkan "Mencari komputer di sekitar…". Pencarian berakhir setelah 15 detik, atau lebih awal jika komputer baru sudah ditemukan dan tidak ada yang baru muncul selama 4 detik. Setelah itu tampil salah satu hasil berikut:

- "Ditemukan N komputer", atau "Tidak ada komputer baru di sekitar". Yang kedua tidak ditampilkan selama masih ada komputer yang menunggu ditambahkan, jadi tidak pernah berdampingan dengan kartu mereka.
- "Ditemukan N komputer baru; seret ke susunan untuk menambahkannya" jika semua komputer baru menunggu ditambahkan, atau "Ditemukan N komputer baru, M di antaranya menunggu ditambahkan" jika hanya sebagian yang menunggu. Setelah Anda menambahkan atau menolak semuanya, baris berubah menjadi "Ditemukan N komputer".

Komputer yang sudah ada di jendela tetap pada posisi dan koneksinya. Komputer yang Anda hapus dari kanvas atau Anda hapus di **Pengaturan** tidak dibuat lagi dengan sendirinya. Komputer itu kembali saat Anda menekan **Temukan** berikutnya atau menjadikan komputer ini komputer utama, dan harus ditambahkan lagi. Menekan **Temukan** juga memunculkan kembali kartu komputer yang Anda tolak.

Kartu menjadi abu-abu tepat setelah Anda melepaskannya. Jika komputer tidak jadi ditambahkan, kartu dapat dipakai lagi setelah lima detik.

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
