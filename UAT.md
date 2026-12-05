# UAT dan backlog
| ID | Milestone | Skenario | Bukti lulus |
|---|---|---|---|
| UAT-01 | M0 | Buat dan pindah kartu lewat mouse dan keyboard | Lane/order sama setelah relaunch |
| UAT-02 | M0 | Gunakan app offline di Wayland dan X11 | Focus, clipboard, scroll dan kontrol tetap berfungsi |
| UAT-03 | M0 | Simulasikan gagal insert event audit | Status dan event keduanya rollback |
| UAT-04 | M1 | Sembunyikan lane, arsipkan dan pulihkan kartu | Preferensi/riwayat bertahan; status tak berubah karena filter |
| UAT-05 | M1 | Ekspor dataset sintetis | Format berversi tanpa secret, jumlah item sesuai |
| UAT-06 | M2 | CI skipped, stale SHA, dan gagal refresh | Tidak dilabeli Passed dan sumber bisa dibuka |
| UAT-07 | M2 | Terima event run/attempt yang sama dua kali | Snapshot tidak duplikat; history lokal tidak ditimpa |
 
Backlog: RFC foundation → GPUI spike → SQLite transactions → board/inspector → Home & search → export/restore → read-only GitHub. Tidak ada task live/provider pada M0.
