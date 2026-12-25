# Indonesian: system notifications sent by the background service.

## While files arrive

notify-receiving =
    { $count ->
        [0] Menerima file dari “{ $name }”…
        [1] Menerima “{ $what }” dari “{ $name }”…
       *[other] Menerima { $count } file dari “{ $name }”…
    }
notify-receiving-no-name =
    { $count ->
        [0] Menerima file dari komputer lain…
        [1] Menerima “{ $what }” dari komputer lain…
       *[other] Menerima { $count } file dari komputer lain…
    }
notify-receiving-sized =
    { $count ->
        [0] Menerima file dari “{ $name }” ({ $size })…
        [1] Menerima “{ $what }” dari “{ $name }” ({ $size })…
       *[other] Menerima { $count } file dari “{ $name }” ({ $size })…
    }
notify-receiving-sized-no-name =
    { $count ->
        [0] Menerima file dari komputer lain ({ $size })…
        [1] Menerima “{ $what }” dari komputer lain ({ $size })…
       *[other] Menerima { $count } file dari komputer lain ({ $size })…
    }
notify-paste-ready =
    { $count ->
        [0] File sudah siap. Tekan tempel lagi untuk menempelkannya
        [1] “{ $what }” sudah siap. Tekan tempel lagi untuk menempelkannya
       *[other] { $count } file sudah siap. Tekan tempel lagi untuk menempelkannya
    }

## Files that did not arrive

notify-failed-connection-lost =
    { $count ->
        [0] File tidak diterima: koneksi ke “{ $name }” terputus
        [1] “{ $what }” tidak diterima: koneksi ke “{ $name }” terputus
       *[other] { $count } file tidak diterima: koneksi ke “{ $name }” terputus
    }
notify-failed-connection-lost-no-name =
    { $count ->
        [0] File tidak diterima: koneksi ke komputer lain terputus
        [1] “{ $what }” tidak diterima: koneksi ke komputer lain terputus
       *[other] { $count } file tidak diterima: koneksi ke komputer lain terputus
    }
notify-failed-no-space =
    { $count ->
        [0] File tidak diterima: ruang penyimpanan komputer ini penuh
        [1] “{ $what }” tidak diterima: ruang penyimpanan komputer ini penuh
       *[other] { $count } file tidak diterima: ruang penyimpanan komputer ini penuh
    }
notify-failed-not-writable = Tidak dapat menjatuhkan ke folder ini: tidak ada izin menulis di sana
notify-failed-path-too-long =
    { $count ->
        [0] File tidak diterima: jalur tujuan terlalu panjang
        [1] “{ $what }” tidak diterima: jalur tujuan terlalu panjang
       *[other] { $count } file tidak diterima: jalur tujuan terlalu panjang
    }
notify-failed-contains-link =
    { $count ->
        [0] File tidak ditransfer: berisi tautan simbolik, yang tidak dapat dibawa saat menyeret. Gunakan salin dan tempel
        [1] “{ $what }” tidak ditransfer: berisi tautan simbolik, yang tidak dapat dibawa saat menyeret. Gunakan salin dan tempel
       *[other] { $count } file tidak ditransfer: berisi tautan simbolik, yang tidak dapat dibawa saat menyeret. Gunakan salin dan tempel
    }
notify-failed-return-lost =
    { $count ->
        [0] File yang diseret kembali ke komputer ini tidak diterima. Seret lagi, atau gunakan salin dan tempel
        [1] “{ $what }” yang diseret kembali ke komputer ini tidak diterima. Seret lagi, atau gunakan salin dan tempel
       *[other] { $count } file yang diseret kembali ke komputer ini tidak diterima. Seret lagi, atau gunakan salin dan tempel
    }
notify-failed-not-sent =
    { $count ->
        [0] File tidak terkirim ke “{ $name }”: komputer itu tidak terhubung, atau pengiriman file ke sana dimatikan
        [1] “{ $what }” tidak terkirim ke “{ $name }”: komputer itu tidak terhubung, atau pengiriman file ke sana dimatikan
       *[other] { $count } file tidak terkirim ke “{ $name }”: komputer itu tidak terhubung, atau pengiriman file ke sana dimatikan
    }
notify-failed-not-sent-no-name =
    { $count ->
        [0] File tidak terkirim ke komputer lain: komputer itu tidak terhubung, atau pengiriman file ke sana dimatikan
        [1] “{ $what }” tidak terkirim ke komputer lain: komputer itu tidak terhubung, atau pengiriman file ke sana dimatikan
       *[other] { $count } file tidak terkirim ke komputer lain: komputer itu tidak terhubung, atau pengiriman file ke sana dimatikan
    }
notify-send-failed =
    { $count ->
        [0] File tidak terkirim: ada file yang tidak dapat dibaca, atau berubah saat dikirim
        [1] “{ $what }” tidak terkirim: file tidak dapat dibaca, atau berubah saat dikirim
       *[other] { $count } file tidak terkirim: ada file yang tidak dapat dibaca, atau berubah saat dikirim
    }
notify-failed-other =
    { $count ->
        [0] File tidak diterima: lihat log RoamKey untuk detailnya
        [1] “{ $what }” tidak diterima: lihat log RoamKey untuk detailnya
       *[other] { $count } file tidak diterima: lihat log RoamKey untuk detailnya
    }

## Files dropped on an app that did not take them; they are kept

notify-failed-cannot-drop = File tidak dapat dijatuhkan di sini. File disimpan ke folder penerimaan
notify-failed-moved-away = Kursor sudah meninggalkan posisi tujuan, jadi tidak ada yang dimasukkan ke aplikasi. File disimpan ke folder penerimaan
notify-failed-input-changed = Ada klik, penekanan tombol, atau perubahan jendela selama transfer, jadi tidak ada yang dimasukkan ke aplikasi. File disimpan ke folder penerimaan
notify-failed-not-accepted = Aplikasi tidak mengonfirmasi penerimaan file. File disimpan ke folder penerimaan. Periksa aplikasinya, lalu seret lagi bila perlu
notify-failed-elevated = Jendela ini berjalan sebagai administrator dan tidak dapat menerima file yang dijatuhkan. File disimpan ke folder penerimaan
notify-failed-folder-gone = Folder asalnya sudah tidak ada, jadi tidak ada yang dimasukkan. File disimpan ke folder penerimaan
notify-failed-not-placed = File tidak dapat dimasukkan ke folder asalnya. File disimpan ke folder penerimaan
notify-failed-no-room = Ruang di disk folder itu tidak cukup, jadi file tidak dapat dimasukkan ke sana. File disimpan ke folder penerimaan

## The transfer window (macOS)

notify-window-waiting = Menunggu komputer lain mengirim…
notify-window-received = Diterima: { $done }
notify-window-received-of = Diterima: { $done } dari { $total }
notify-window-placing = Memasukkan ke “{ $folder }”…
notify-window-done-folder =
    { $count ->
        [0] File dimasukkan ke “{ $folder }”
        [1] “{ $what }” dimasukkan ke “{ $folder }”
       *[other] { $count } file dimasukkan ke “{ $folder }”
    }
notify-window-done-app =
    { $count ->
        [0] File dimasukkan ke aplikasi
        [1] “{ $what }” dimasukkan ke aplikasi
       *[other] { $count } file dimasukkan ke aplikasi
    }
notify-window-pasted =
    { $count ->
        [0] File diterima dan ditempelkan
        [1] “{ $what }” diterima dan ditempelkan
       *[other] { $count } file diterima dan ditempelkan
    }
notify-window-cancelled =
    { $count ->
        [0] Penerimaan file dibatalkan
        [1] Penerimaan “{ $what }” dibatalkan
       *[other] Penerimaan { $count } file dibatalkan
    }
notify-window-cancel = Batalkan
notify-window-reveal = Tampilkan di Finder
notify-window-close = Tutup

## Links that were left out

notify-links-skipped = { $count } tautan tidak ditransfer (tautan simbolik tidak dapat dikirim ke Windows)
notify-links-skipped-rest = { $count } tautan tidak ditransfer (tautan simbolik tidak dapat dikirim ke Windows); file lainnya diterima
notify-links-not-sent = { $count } tautan tidak dikirim (tautan simbolik dan junction tidak dapat dikirim ke komputer lain)
notify-links-not-sent-rest = { $count } tautan tidak dikirim (tautan simbolik dan junction tidak dapat dikirim ke komputer lain); file lainnya dikirim

## Files that were renamed

notify-renamed-head = { $count } nama tidak bisa dipakai di komputer ini dan diganti:
notify-renamed-item = { $from } → { $to }
notify-renamed-more = dan { $count } lagi; daftar lengkap ada di log RoamKey
notify-renamed-more-short = dan { $count } lagi

## Long text

notify-text-too-long = Teks ini terlalu panjang untuk disalin ke komputer lain ({ $size }, batasnya { $limit }). Simpan sebagai file, lalu salin file-nya.
notify-text-peer-outdated = “{ $name }” perlu RoamKey versi lebih baru untuk menerima teks panjang. Teks pendek tetap berfungsi.
notify-text-peer-outdated-no-name = Komputer lain perlu RoamKey versi lebih baru untuk menerima teks panjang. Teks pendek tetap berfungsi.
notify-text-failed = Teks panjang yang disalin di “{ $name }” tidak sampai. Salin lagi.
notify-text-failed-no-name = Teks panjang yang disalin di komputer lain tidak sampai. Salin lagi.
notify-text-receiving = Menerima teks panjang dari “{ $name }” ({ $size })…
notify-text-receiving-no-name = Menerima teks panjang dari komputer lain ({ $size })…
notify-text-ready = Teks panjang sudah sampai. Sekarang bisa ditempel.

## Other

notify-peer-unsupported = “{ $name }” belum mendukung transfer file. Keyboard, mouse, dan papan klip teks tetap berfungsi.
notify-peer-unsupported-no-name = Komputer lain belum mendukung transfer file. Keyboard, mouse, dan papan klip teks tetap berfungsi.
notify-unnamed-files = File

## Keys not delivered
notify-keys-undelivered = { $count } penekanan tombol tidak sampai ke “{ $name }”. Periksa isinya di sana.
notify-keys-undelivered-no-name = { $count } penekanan tombol tidak sampai ke komputer lain. Periksa isinya di sana.
