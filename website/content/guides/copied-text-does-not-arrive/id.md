---
title: Mengapa teks yang saya salin tidak sampai di komputer lain?
description: "Saat teks yang disalin tidak sampai ke komputer lain: tes singkat, lalu penyebabnya satu per satu, dari sakelar dan aplikasi yang dikecualikan hingga teks panjang dan port TCP."
author: team
published: 2026-12-29
updated: 2026-12-29
coverAlt: Judul panduan ini di samping logo RoamKey
topic: t010
product: 0.19.2
related: [docs/clipboard-sync, guides/copy-and-paste-between-computers, guides/computers-cannot-connect]
---

Biasanya karena salah satu dari alasan ini: komputer tidak terhubung saat Anda menyalin, sebuah sakelar papan klip mati di salah satunya, aplikasinya ada di daftar aplikasi yang dikecualikan, atau teksnya panjang dan memerlukan syarat tambahan. Salin lagi satu baris pendek lebih dulu. Sampai atau tidaknya baris itu menunjukkan di mana Anda perlu mencari.

## Mulai dengan satu baris pendek

Buka editor teks biasa, salin beberapa kata, gerakkan kursor ke komputer lain, lalu tempel di sana.

![Sebaris teks yang disalin di Mac ditempel ke sebuah pesan di komputer Windows](/media/clipboard.en.webp)

| Yang terjadi | Di mana mencarinya |
| --- | --- |
| Baris pendek sampai, begitu pula teks Anda saat disalin lagi | Salinan pertama dibuat terlalu awal. Lihat "Salinan dibuat terlalu awal" |
| Baris pendek sampai, teks panjang tidak | Lihat "Teksnya panjang" |
| Baris pendek sampai, salinan dari satu aplikasi tertentu tidak | Lihat "Aplikasinya dikecualikan" dan "Itu bukan teks biasa" |
| Hanya sampai di satu arah | Lihat "Sebuah sakelar mati" |
| Tidak ada yang sampai di kedua arah | Lihat "Komputer tidak terhubung", lalu "Sebuah sakelar mati" |

## Komputer tidak terhubung

Teks hanya berpindah antarkomputer yang terhubung. Lihat jendela komputer utama: ubin komputer lain itu harus bertuliskan "Terhubung". Jika tertulis "Menghubungkan…", "Terputus", atau "Offline", selesaikan itu lebih dulu; langkah-langkahnya ada di [Komputer tidak saling menemukan atau tidak terhubung](/guides/computers-cannot-connect/).

![Jendela komputer utama dengan empat komputer di sekeliling komputer utama: satu terhubung, satu sedang menghubungkan, satu terputus, dan satu offline](/media/window-offline.en.webp)

Komputer yang masih menunggu sebagai kartu di bawah **Komputer yang menunggu ditambahkan** juga tidak menerima teks, dan komputer utama mengabaikan apa yang disalin di sana. Seret kartunya ke susunan.

Saat Anda menyalin antara dua komputer yang dikendalikan, teks melewati komputer utama. Keduanya harus terhubung ke komputer utama.

## Salinan dibuat terlalu awal

RoamKey tidak mengirim belakangan apa yang terlewat. Teks harus disalin lagi dalam kasus berikut:

- Anda menyalinnya sebelum menambahkan komputer lain itu.
- Anda menyalinnya saat komputer lain itu dalam mode tidur, offline, atau terputus. Salinan seperti itu tidak disimpan untuk nanti, di arah mana pun.
- Anda menyalin dua hal hampir pada saat yang sama. RoamKey memeriksa papan klip secara berkala, dan dua salinan yang sangat cepat dapat dianggap satu.

**Salin sesuatu yang lain di antaranya.** RoamKey tidak mengirim teks pendek yang sama dua kali berturut-turut, meskipun salinan pertama tidak pernah sampai. Salin kata lain apa saja lebih dulu, tunggu sedetik, lalu salin lagi teks Anda. Ini berlaku untuk setiap "salin lagi" di halaman ini.

Ada satu kasus khusus. Jika komputer utama terhubung ke sebuah komputer dengan sendirinya pada versi lama, yaitu versi yang belum bertanya tentang komputer baru, komputer itu tidak menerima teks sampai Anda pernah menggerakkan kursor ke sana satu kali.

## Sebuah sakelar mati

Setiap arah memiliki sakelarnya sendiri, dan kedua komputer harus mengizinkannya. Satu sakelar yang mati, di sisi mana pun, menghentikan arah itu dan membiarkan arah yang lain tetap berfungsi.

![Dua komputer dengan satu sakelar untuk setiap arah papan klip: saat salah satunya dimatikan, salinan berhenti di sebuah penghalang, dan arah yang lain tetap terbuka](/media/clipboard-direction.webp)

Inilah sakelarnya jika satu komputer adalah komputer utama dan mengendalikan yang lain:

| Arah | Di komputer utama | Di komputer yang dikendalikan |
| --- | --- | --- |
| Dari komputer utama ke komputer yang dikendalikan | **Bagikan papan klip ke komputer itu** | **Terima papan klip dari komputer itu** |
| Dari komputer yang dikendalikan ke komputer utama | **Terima papan klip dari komputer itu** | **Kirim balik papan klip ke komputer itu** |

1. Di komputer utama, buka menu pada ubin komputer itu dan pilih **Detail…**. Pengaturan terbuka dengan baris komputer itu terbuka.
2. Di komputer yang dikendalikan, buka **Pengaturan** dan bentangkan baris komputer utama di bawah Koneksi masuk.
3. Aktifkan yang masih mati. Perubahan berlaku seketika. Kemudian salin kata lain, dan setelah itu salin lagi teks Anda.

Koneksi baru dimulai dengan semua sakelar ini aktif. Tiga hal masih dapat membuatnya mati: seseorang mematikannya, koneksinya berasal dari versi sebelum 0.18.0, atau entri di `config.toml` ditulis manual. Dalam entri seperti itu, kunci papan klip yang tidak ada dianggap mati. Kunci-kuncinya tercantum di [Pengaturan berbagi bawaan](/docs/configuration/#sharing-defaults).

Sakelar **Kirim file** dan **Terima file** tidak memengaruhi teks.

## Aplikasinya dikecualikan

RoamKey dapat menahan salinan dari aplikasi pilihan tetap di komputer tempat salinan itu dibuat. RoamKey memeriksa aplikasi mana yang berada di depan pada saat Anda menyalin.

1. Di komputer tempat Anda menyalin, buka **Pengaturan**.
2. Di bawah Privasi papan klip, pilih **Kelola**.
3. Jika aplikasi itu ada di daftar padahal tidak seharusnya, hapus dari sana. Kemudian salin kata lain, dan setelah itu salin lagi teks Anda. Daftar ini hanya milik komputer ini; komputer lain memiliki daftarnya sendiri.

Di Mac ada alasan kedua. Banyak pengelola kata sandi menandai salinannya sebagai tersembunyi, dan RoamKey tidak pernah mengirimnya, bahkan jika aplikasinya tidak ada di daftar. Ini memang disengaja, dan tidak ada yang perlu diperbaiki. Tanda itu adalah [konvensi di antara aplikasi Mac](https://nspasteboard.org/).

## Teksnya panjang

Teks yang lebih panjang dari beberapa kilobyte menempuh jalur berbeda: komputer lain mengambilnya lewat koneksi TCP terenkripsi yang juga dipakai file. Teks pendek tidak memerlukan semua itu, dan karena itulah baris pendek dapat sampai sementara dokumen panjang tidak. Periksa tiga hal.

- **Versinya.** Kedua komputer memerlukan RoamKey 0.19.2 atau yang lebih baru. Sebelum itu, teks panjang hilang tanpa pesan.
- **Port TCP.** TCP memakai nomor yang sama dengan port UDP untuk keyboard dan mouse, yaitu 4252 kecuali Anda mengubahnya. Jika hanya UDP yang terbuka di firewall, kursor dan teks pendek berfungsi sedangkan teks panjang tidak. Port itu harus terbuka di komputer yang dikendalikan, untuk kedua arah. Di Windows, aturan yang ditambahkan RoamKey juga mencakup TCP. Di Linux, `sudo roamkey firewall` hanya membuka UDP, jadi izinkan sendiri port TCP-nya. Lihat [Firewall dan port](/docs/command-line/#firewall-and-ports).
- **Ukurannya.** Satu salinan dapat memuat teks hingga 100 MiB. Yang lebih panjang tidak dikirim. Simpan sebagai file; antara Mac dan komputer Windows Anda dapat [menyalin file itu](/docs/copying-files/) sebagai gantinya.

Notifikasi membantu membedakan ketiganya. Tidak ada yang menyebut port TCP, dan jika komputer tempat Anda menyalin yang menjalankan versi lama, tidak ada yang muncul.

| Notifikasi | Di mana munculnya | Yang perlu dilakukan |
| --- | --- | --- |
| "Teks ini terlalu panjang untuk disalin ke komputer lain" | Di tempat Anda menyalin | Simpan teks sebagai file |
| "perlu RoamKey versi lebih baru untuk menerima teks panjang" | Di tempat Anda menyalin | Perbarui RoamKey di komputer yang disebutkan |
| "tidak sampai. Salin lagi." | Di tempat Anda ingin menempel | Salin lagi; jika muncul kembali, periksa port TCP |
| "Menerima teks panjang dari" | Di tempat Anda ingin menempel | Tunggu. Setelah itu muncul "Teks panjang sudah sampai. Sekarang bisa ditempel." atau pesan bahwa teksnya tidak sampai |

Antara dua komputer yang dikendalikan, semua pesan kecuali yang pertama dapat muncul di komputer utama sebagai gantinya. Di Windows dan Linux, notifikasi ini hanya muncul selama proses jendela RoamKey berjalan, tidak jika hanya layanan latar belakang yang berjalan.

Teks panjang masih baru dan sejauh ini baru diuji di macOS, belum di komputer Windows atau Linux sungguhan. Linux memiliki beberapa batasan sendiri: di sana, teks panjang yang sama juga tidak dikirim dua kali berturut-turut, dan di X11 sebagian program mungkin tidak dapat menempelkan teks yang sangat panjang. Lihat [Teks panjang](/docs/clipboard-sync/#long-text).

## Itu bukan teks biasa

RoamKey menyinkronkan teks biasa, serta file antara Mac dan komputer Windows. Gambar, tangkapan layar, dan format tidak disinkronkan. Untuk mengirim gambar antara Mac dan komputer Windows, simpan dulu gambarnya, lalu salin file yang tersimpan itu di Finder atau File Explorer.

## Jika masih tidak sampai

Catat sistem yang Anda pakai, versi di masing-masing, arah yang gagal, dan apakah baris pendek sampai. RoamKey menyimpan log di setiap komputer; [Command line](/docs/command-line/) menyebutkan lokasinya. Dengan rincian ini, [buka issue di GitHub](https://github.com/xanto-ai/roamkey/issues). Jangan sertakan teks yang Anda salin jika bersifat pribadi.
