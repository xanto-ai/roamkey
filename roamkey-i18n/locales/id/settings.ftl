# Indonesian: settings window, release shortcut and language setting.

language-save-failed = Pengaturan bahasa tidak dapat disimpan
language-title = Bahasa
language-follow-system = Sama dengan sistem

## Settings window, warnings at the top

settings-capture-status-title = Status pembacaan dan pelaksanaan input
settings-capture-disabled-title = Pembacaan input nonaktif
settings-capture-disabled-hint = Diperlukan untuk koneksi keluar dan masuk.
settings-emulation-disabled-title = Pelaksanaan input nonaktif
settings-emulation-disabled-hint = Diperlukan untuk koneksi masuk.
settings-reenable = Aktifkan lagi
settings-relaunch-required-title = Perlu diluncurkan ulang
settings-relaunch-required-hint = “Aksesibilitas” sudah diberikan — luncurkan ulang RoamKey untuk mengaktifkan pembacaan dan pelaksanaan input.
settings-relaunch = Luncurkan ulang
settings-grant-hint = Berikan izin “Aksesibilitas” untuk mengaktifkan.
settings-grant = Berikan
settings-relaunch-manually = Tutup RoamKey lalu buka kembali.

## Settings window, "General" group

settings-general-title = Umum
settings-hostname-port-title = Nama host & port
settings-hostname-unknown = Nama host tidak dapat ditentukan
settings-fingerprint-title = Sidik jari sertifikat
settings-launch-at-login = Buka saat login
settings-launch-at-login-hint = Mulai RoamKey di latar belakang saat Anda login
settings-port-failed = Port tidak diubah: { $detail }

## Settings window, "Outgoing Auto-Release" group

settings-auto-release-title = Lepas otomatis saat mengendalikan
settings-auto-release-hint = Pelepasan cadangan saat komputer yang dikendalikan tidak dapat memberi tahu bahwa kursor sudah mencapai tepinya — biasanya karena layarnya terkunci. Tidak berpengaruh pada komputer yang melepaskan sendiri; pintasan pelepasan kursor tetap berfungsi dalam kedua kasus.
settings-release-threshold-title = Ambang pelepasan
settings-release-threshold-hint = Berapa piksel kursor harus terus didorong ke tepi tempatnya masuk sebelum dilepaskan otomatis.
settings-threshold-disabled = Nonaktif
settings-threshold-px = { $n } px
settings-threshold-off = mati

## Settings window, "Outgoing Connections" group

settings-outgoing-title = Koneksi keluar
settings-add = Tambah
settings-no-connections-title = Tidak ada koneksi
settings-no-connections-hint = Tambahkan komputer baru lewat tombol +.

## Settings window, "Incoming Connections" group

settings-incoming-title = Koneksi masuk
settings-authorize = Otorisasi
settings-no-devices-title = Belum ada komputer terdaftar
settings-no-devices-hint = Otorisasi komputer baru lewat tombol “Otorisasi”.

## Settings window, "Network Discovery" group

settings-discovery-title = Penemuan jaringan
settings-discovery-hint = Umumkan (dan gunakan) catatan Bonjour agar komputer lain dapat memilih antarmuka pilihan OS pada komputer dengan beberapa koneksi jaringan. Matikan di jaringan yang memblokir multicast mDNS dengan firewall.
settings-mdns-title = Penemuan mDNS
settings-mdns-hint = Gunakan _roamkey._udp.local. untuk petunjuk urutan layanan.

## Settings window, "Clipboard Privacy" group

settings-clipboard-privacy-title = Privasi papan klip
settings-clipboard-privacy-hint = Aplikasi dalam daftar ini tidak pernah membagikan papan klip ke komputer lain — berguna untuk pengelola kata sandi dan alat lain yang isinya tidak ingin Anda sinkronkan.
settings-suppressed-apps = Aplikasi yang dikecualikan
settings-apps-count = { $n } aplikasi
settings-manage = Kelola

## Settings window, "Release Shortcut" group

shortcut-title = Pintasan pelepasan
shortcut-hint = Tahan pintasan ini untuk melepaskan kursor kembali ke komputer ini saat komputer lain sedang menguasainya. Klik tombol pintasan lalu tekan kombinasi baru untuk mengubahnya.
shortcut-release-title = Lepaskan mouse
shortcut-release-hint = Bawaan: Ctrl + Shift + Alt + Super.
shortcut-button-tooltip = Klik lalu tekan kombinasi tombol untuk menetapkan pintasan pelepasan. Esc membatalkan.
shortcut-click-to-set = Klik untuk mengatur
shortcut-press = Tekan pintasan…

## Settings window, "About" group

settings-about-title = Mengenai
settings-version-title = Versi
settings-version-value = { $version } · kompilasi { $commit }
settings-copy-version-tooltip = Salin detail versi lengkap
settings-built-title = Dikompilasi
settings-source-title = Kode sumber

## Messages shown for a few seconds in the settings window or the main window

settings-mac-unlocked = Mac sudah tidak terkunci. Gerakkan kursor melewati tepi layar yang diatur untuk melanjutkan penerusan.
settings-local-unsupported = { $name } menyalin file, tetapi komputer ini belum mendukung transfer file.
settings-local-unsupported-no-name = Komputer lain menyalin file, tetapi komputer ini belum mendukung transfer file.
