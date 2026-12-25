---
title: Jadikan komputer lain sebagai komputer utama tanpa kehilangan susunan
description: Klik Ambil alih sebagai komputer utama di komputer yang dikendalikan untuk memindahkan peran itu ke sana. Apa yang dilakukan komputer lain, dan jika komputer utama offline.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Judul halaman tentang mengganti komputer utama ini, di samping logo RoamKey dengan latar gelap
product: 0.19.2
order: 5
guide: [changing-the-host]
related: [docs/who-may-control, docs/arranging-computers, docs/encryption]
---

Di komputer yang dikendalikan, klik **Ambil alih sebagai komputer utama**. Komputer ini menjadi komputer utama dan komputer utama yang lama menjadi komputer yang dikendalikan. Susunan tetap sama: semua komputer mempertahankan posisi relatifnya. Komputer lain mengikuti komputer utama yang baru dengan sendirinya.

![Komputer yang dikendalikan menjadi komputer utama dengan satu klik dan menampilkan susunan yang sama](/media/handover.en.webp)

## Yang dilakukan komputer lain

Komputer utama yang lama memberi tahu komputer lain lewat koneksi terenkripsinya, dan hanya komputer miliknya yang diberi tahu. Komputer-komputer itu bergabung dengan komputer utama yang baru tanpa bertanya, dengan dua syarat: komputer utama yang baru ada di susunan yang mereka simpan, dan Anda belum menekan **Putuskan** pada mereka.

- Komputer dengan **Tanya sebelum bergabung dengan komputer utama** yang aktif akan bertanya: "Komputer utama telah menyerahkan kendali ke “…”. Gabung?", dengan nama komputer utama yang baru di antara tanda kutip.
- Komputer yang saat itu offline mengikuti saat ia kembali.

![Pertanyaan pada komputer yang dikendalikan setelah komputer utamanya menyerahkan kendali ke komputer lain, dengan tombol “Jangan gabung” dan “Gabung”](/media/window-handed-over.en.webp)

## Komputer mana yang dianggap sudah diizinkan

Komputer yang sudah ada di susunan diperlakukan sebagai sudah diizinkan di komputer utama yang baru. Komputer itu tidak menampilkan "Menunggu ditambahkan", langsung terhubung, dan menempati sel lamanya.

Komputer yang muncul setelah serah terima menunggu ditambahkan seperti biasa, dan Anda menyeretnya masuk. Lihat [Menambahkan komputer](/docs/adding-a-computer/).

## Jika komputer utama yang lama offline

Saat komputer utama yang lama offline, tombol dinonaktifkan dan bertuliskan "Komputer utama sedang offline. Putuskan dulu, lalu jadikan komputer ini komputer utama".

1. Tekan **Putuskan**.
2. Tekan **Jadikan ini komputer utama**.

![Jendela komputer yang dikendalikan yang komputer utamanya sedang offline](/media/window-host-offline.en.webp)

Ini bukan serah terima, jadi komputer lain harus ditambahkan lagi di komputer utama yang baru.

## Pesan lainnya

- "Gagal mengambil alih: komputer utama tidak menjawab"
- "Gagal mengambil alih: komputer utama menolak"
- "Komputer utama menjalankan RoamKey versi lama yang tidak dapat menyerahkan kendali"
- "Komputer utama sedang menyerahkan kendali ke komputer lain"

## Batasan

Komputer yang menjalankan versi sebelum kanvas susunan tidak dapat mengambil alih atau diambil alih sebagai komputer utama. Batasan lain dari susunan tercantum di [Menyusun komputer Anda](/docs/arranging-computers/#limits).

Apa yang dilakukan komputer yang dikendalikan saat komputer utama yang berbeda muncul tanpa serah terima dijelaskan di [Siapa yang boleh mengendalikan komputer](/docs/who-may-control/).
