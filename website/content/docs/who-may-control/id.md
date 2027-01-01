---
title: Siapa yang boleh mengendalikan komputer, dan kapan komputer bertanya lebih dulu
description: Kapan komputer bergabung dengan komputer utama sendiri, kapan ia bertanya kepada Anda, fungsi Putuskan, dan yang terjadi saat komputer utama offline atau berganti.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Judul halaman tentang bergabung dengan komputer utama ini, di samping logo RoamKey dengan latar gelap
product: 0.19.5
order: 3
guide: [who-may-control-a-computer]
related: [docs/adding-a-computer, docs/changing-the-host, docs/encryption]
---

Komputer bergabung dengan komputer utama sendiri hanya dalam satu situasi: ia belum pernah bergabung dengan komputer utama, ia melihat tepat satu, dan ia tidak melihat komputer utama lain sejak RoamKey dimulai. Dalam situasi lain, ia bertanya kepada Anda, atau tidak melakukan apa pun. Komputer yang pernah bergabung dengan komputer utama hanya menerima komputer utama itu.

![Jendela komputer yang dikendalikan: terhubung ke komputer utamanya, dengan tombol “Putuskan” dan “Ambil alih sebagai komputer utama”](/media/window-member.en.webp)

## Yang terjadi dalam setiap situasi

Tabel menjelaskan komputer yang akan dikendalikan. Dalam pesan, NAME adalah nama komputer utama.

| Situasi | Yang terjadi |
| --- | --- |
| Belum pernah bergabung dengan komputer utama dan melihat tepat satu, dan tidak melihat komputer utama lain sejak RoamKey dimulai | Komputer bergabung dengan komputer utama itu secara otomatis, setelah mengamati sekitar 3 detik kalau-kalau ada komputer utama lain muncul pada saat yang sama. |
| Belum pernah bergabung dengan komputer utama, melihat tepat satu, tetapi telah melihat dua atau lebih sejak RoamKey dimulai | Komputer tidak bergabung sendiri. Komputer bertanya, seperti untuk komputer utama baru saat **Tanya sebelum bergabung dengan komputer utama** aktif: "Komputer utama “NAME” ingin mengendalikan komputer ini. Gabung ke sana?" dengan **Gabung** dan **Jangan gabung**. |
| Belum pernah bergabung dengan komputer utama dan melihat beberapa | Komputer mencantumkannya ("Ada beberapa komputer utama di sekitar. Pilih salah satu") dan menunggu Anda memilih satu dengan **Gabung**. Jika Anda menolak satu, sisanya tetap tidak digabungkan secara otomatis. |
| Pernah bergabung dengan komputer utama | Komputer hanya menerima komputer utama itu. Saat komputer utama kembali, koneksi dilanjutkan sendiri. |
| Komputer utama yang berbeda muncul | Komputer tidak bergabung. Komputer bertanya: "Komputer utama “NAME” ingin mengendalikan komputer ini. Gabung ke sana?" dengan **Gabung** dan **Jangan gabung**. Jika Anda bergabung, komputer utama sebelumnya langsung kehilangan akses. **Jangan gabung** diingat sampai RoamKey dimulai ulang. |
| **Tanya sebelum bergabung dengan komputer utama** aktif | Setiap komputer utama baru ditanyakan lebih dulu. Komputer utama yang sudah menjadi tempat komputer ini bergabung tersambung kembali tanpa bertanya. |
| Anda menekan **Putuskan** | Komputer utama langsung kehilangan akses dan komputer kembali ke layar utama. Komputer tidak pernah tersambung kembali sendiri: saat komputer utama itu ada di jaringan, layar utama menawarkan "Hubungkan ulang ke NAME", dan hanya mengeklik tombol itu yang memulihkan koneksi. Mengklik **Jadikan ini komputer utama** di komputer ini juga mengakhiri keadaan terputus. |

![Pertanyaan yang diajukan komputer sebelum bergabung dengan komputer utama yang bukan miliknya, dengan tombol “Jangan gabung” dan “Gabung”](/media/window-stranger-host.en.webp)

## Tanya sebelum bergabung dengan komputer utama

Sakelar **Tanya sebelum bergabung dengan komputer utama** ada di **Pengaturan**, di grup Koneksi masuk. Aktifkan jika sebuah komputer tidak boleh bergabung dengan komputer utama baru tanpa jawaban Anda. Sampai Anda menjawab, komputer itu tidak ditampilkan di jendela komputer utama tersebut.

![Sakelar “Tanya sebelum bergabung dengan komputer utama” di jendela Pengaturan, dalam keadaan aktif](/media/window-ask-before.en.webp)

Catatan komputer utama yang pernah dilihat sebuah komputer disimpan hanya selama RoamKey berjalan. Alasannya dijelaskan di [Cara RoamKey mengenkripsi koneksi](/docs/encryption/#how-a-computer-decides-to-join).

## Saat komputer utama offline atau berhenti menjadi komputer utama

Jika komputer utama hilang dari jaringan karena ditutup atau masuk mode tidur, komputer yang dikendalikan tetap di layarnya dan menampilkan "Komputer utama sedang offline". Komputer pulih sendiri saat komputer utama kembali.

Jika komputer utama berhenti menjadi komputer utama, komputer kembali ke layar utama tetapi tetap mengingatnya, dan bergabung lagi saat ia menjadi komputer utama kembali.

## Dua komputer utama sekaligus

Komputer yang sendiri adalah komputer utama tidak pernah bergabung dengan komputer utama lain. Jika dua komputer dijadikan komputer utama pada waktu hampir bersamaan, keduanya tetap menjadi komputer utama dan komputer lain meminta Anda memilih.

![Jendela komputer yang melihat dua komputer utama di sekitar dan bertanya mana yang akan diikuti](/media/window-choose-host.en.webp)

Untuk memindahkan peran komputer utama dari satu komputer ke komputer lain dengan sengaja, lihat [Jadikan komputer lain sebagai komputer utama](/docs/changing-the-host/). Cara komputer utama memperlakukan komputer yang mengumumkan dirinya dijelaskan di [Menambahkan komputer](/docs/adding-a-computer/).
