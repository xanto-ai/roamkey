# Indonesian: permission guide, lock recovery, fingerprint, authorization and clipboard privacy windows.

## Permission guide (macOS only)

perm-title = Siapkan RoamKey
perm-accessibility-title = Aksesibilitas
perm-accessibility-hint = Memungkinkan RoamKey menggerakkan penunjuk dan mengetik di Mac ini saat Anda mengendalikannya dari komputer lain.
perm-open-settings = Buka Pengaturan Sistem
perm-input-monitoring-title = Pengawasan Input
perm-input-monitoring-hint = Memungkinkan RoamKey mengikuti keyboard dan mouse Mac ini agar dapat berpindah ke komputer Anda yang lain.
perm-restart-explain = “Aksesibilitas” sudah aktif, dan hanya itu yang dibutuhkan RoamKey agar berfungsi. Mulai ulang RoamKey untuk mulai menggunakannya; Anda dapat mengaktifkan “Pengawasan Input” nanti.
perm-restart = Mulai ulang RoamKey
perm-headline-missing = RoamKey membutuhkan { $n } izin lagi
perm-summary-waiting = macOS hanya mengizinkan Anda mengaktifkannya sendiri. Untuk setiap item yang belum diizinkan, klik “Buka Pengaturan Sistem” lalu aktifkan RoamKey.
perm-footer-waiting = Jendela ini diperbarui sendiri. Setelah semuanya diizinkan, RoamKey memulai ulang secara otomatis.
perm-headline-all-allowed = Semuanya diizinkan
perm-summary-checking = Memeriksa lagi…
perm-headline-all-set = Semua siap
perm-summary-relaunching = Semua izin sudah diberikan. RoamKey sedang memulai ulang agar izin berlaku…
perm-headline-restarting = Memulai ulang RoamKey
perm-summary-relaunching-ax = “Aksesibilitas” sudah aktif. RoamKey sedang memulai ulang agar berlaku…
perm-summary-reopen-all = Semua izin sudah diberikan. Tutup RoamKey lalu buka kembali agar izin berlaku.
perm-footer-cannot-restart = RoamKey ini tidak dapat memulai ulang sendiri.
perm-headline-almost-done = Hampir selesai
perm-summary-reopen-ax = “Aksesibilitas” sudah aktif. Tutup RoamKey lalu buka kembali agar berlaku.
perm-allowed = Diizinkan
perm-not-allowed = Tidak diizinkan

## Lock recovery window (macOS only)

lock-hide = Sembunyikan
lock-hide-tooltip = Sembunyikan panduan ini; status kunci Mac tidak berubah
lock-locked-title = Mac terkunci
lock-locked-instructions = RoamKey menghentikan sementara penerusan dan mengembalikan keyboard ke Mac. Gunakan keyboard yang terpasang langsung pada Mac: tekan Shift satu kali untuk membangunkannya tanpa memasukkan karakter, lalu tunggu. Jika jendela ini masih menyatakan terkunci, ketik kata sandi Mac Anda lalu tekan Return.
lock-locked-assurance = Tidak ada yang dimasukkan di sini. RoamKey tidak pernah membaca, menyimpan, atau mengirim kata sandi Anda.
lock-locked-status = Menunggu konfirmasi bahwa kunci sudah dibuka…
lock-unavailable-title = Status Mac tidak tersedia
lock-unavailable-instructions = RoamKey tidak lagi dapat memastikan status kunci Mac. Jangan ketik kata sandi Anda selama pesan ini ditampilkan. Alihkan monitor ke Mac, gunakan Touch ID atau Apple Watch, atau gunakan sakelar input perangkat keras Anda.
lock-unavailable-assurance = RoamKey tidak akan pernah meminta atau mengirim kata sandi Mac Anda.
lock-unavailable-status = Menunggu Mac terhubung kembali…
lock-unlocked-title = Mac tidak terkunci
lock-unlocked-instructions = Gerakkan penunjuk melewati tepi layar yang diatur untuk memulai sesi penerusan baru.
lock-unlocked-assurance = Sesi penerusan sebelumnya tidak dilanjutkan secara otomatis.
lock-unlocked-status = Terkonfirmasi tidak terkunci
lock-peer-source = Status terautentikasi dari { $addr }

## Windows for adding and confirming a computer

authorize-title = Komputer belum diotorisasi
authorize-explain = Komputer yang belum diotorisasi mencoba terhubung. Ingin mengotorisasi komputer tersebut?
fingerprint-sha256 = Sidik jari SHA-256
fingerprint-title = Tambahkan sidik jari sertifikat
fingerprint-explain = Sidik jari sertifikat adalah pengenal unik sebuah komputer.
fingerprint-where = Anda dapat menemukannya di bagian `Umum` pada komputer yang ingin Anda hubungkan.
fingerprint-description = Deskripsi
fingerprint-confirm = Konfirmasi

## Clipboard privacy window

privacy-suppressed-hint = Jika aplikasi terdepan di komputer ini cocok dengan salah satu entri di bawah, isi papan klip dari aplikasi itu tidak akan disiarkan ke komputer lain.
privacy-empty = Belum ada aplikasi yang dikecualikan — tambahkan di bawah.
privacy-add-title = Tambahkan aplikasi
privacy-add-button = Tambahkan ke daftar pengecualian
privacy-app-picker-title = Aplikasi
privacy-pick-hint = Pilih aplikasi yang sedang berjalan untuk dikecualikan.
privacy-remove-tooltip = Hapus dari daftar pengecualian
