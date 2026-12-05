# UAT dan backlog Linux Kanban
v0.2 · Draft · 5 Desember 2026

## Baseline yang sudah diuji

[CI untuk PR #2](https://github.com/ihalotec/linux-kanban/actions/runs/47520637409) lulus untuk M0a: format, Clippy, dua tes Rust in-memory, tiga tes SQLite yang berdiri sendiri, dan build. Identitas kandidat tercatat di [desain teknis](ENGINEERING.md#ci-review-dan-keterlacakan). Tidak ada hasil penerimaan Rust–SQLite atau desktop. Semua skenario di bawah menggunakan data sintetis.

| ID | Tahap | Skenario | Bukti lulus |
|---|---|---|---|
| UAT-01 | M0c | Pada papan tiga lane, buat kartu; pindahkan lintas lane dengan mouse, pindah dalam lane dengan keyboard, lalu restart | Kedua jalur memanggil command yang sama; lane/urutan/History setelah restart persis sama dengan state setelah commit |
| UAT-02 | M0c | Mulai tanpa jaringan pada Wayland Debian/labwc native dan sesi X11, masing-masing pada 100% dan 150% | Jendela tampil; focus keyboard, clipboard, scroll dan drag bekerja di keempat kombinasi. Catat backend dan metode uji; XWayland tidak dihitung sebagai Wayland native |
| UAT-03 | M0b | Paksa insert event gagal setelah perubahan posisi, melalui command Rust yang memakai SQLite | Tidak ada perubahan posisi atau event, termasuk setelah reopen; UI kelak menerima kegagalan, bukan sukses |
| UAT-04 | M1 | Sembunyikan satu kolom, ganti proyek, buka ulang; arsipkan dan pulihkan kartu | Preferensi per proyek bertahan, filter tidak mengubah status, dan pemulihan mempertahankan ID serta riwayat |
| UAT-05 | M1 | Ekspor dataset dengan dua ID berdekatan `9007199254740992` dan `9007199254740993` | JSON punya versi; kedua ID tetap string yang berbeda setelah parse, referensinya tepat, tidak ada token atau log mentah |
| UAT-06 | M2 | Masukkan run skipped, kandidat base baru/head sama, checkout tidak sesuai, dan refresh jaringan gagal | Tidak ada Passed palsu; snapshot sebelumnya tetap dapat dibuka dan freshness terpisah dari hasil run |
| UAT-07 | M2 | Masukkan snapshot run/attempt yang sama dua kali, lalu attempt baru | Duplikat tidak bertambah, attempt baru bisa ditelusuri, dan audit lokal tidak berubah |
| UAT-08 | M0b | Tambah kartu dengan ID maksimum, uji nol, `i64::MAX + 1`, duplikat, dan perpindahan lintas proyek | ID maksimum bertahan identik setelah reopen; input tidak valid ditolak tanpa kartu atau event parsial |
| UAT-09 | M0b | Reorder dalam satu lane ke dua arah, lakukan no-op, lalu pindah lintas lane | Posisi deterministik, no-op tanpa event, dan setiap perpindahan valid tercatat tepat satu kali setelah reopen |
| UAT-10 | M0c | Build crate GPUI dan toolchain yang dipin, jalankan fixture 500 kartu | Build locked dan GUI dicatat sebagai bukti berbeda; rekam cold start, idle CPU/RSS, latensi reorder, serta konfigurasi mesin. Belum ada ambang performa yang disetujui |

## Urutan kerja

1. **M0a:** catat baseline core dan desain; draft, bukan rilis.
2. **M0b:** buat adapter SQLite dan jalankan UAT-03, UAT-08, UAT-09 melalui Rust.
3. **M0c:** buktikan build GPUI sebelum menilai UI. Jalankan UAT-01, UAT-02, UAT-10; catat alasan pindah ke egui/eframe bila perlu.
4. **M1:** lengkapi Home, lima status, filter, arsip, dan ekspor. **M2:** tampilkan snapshot GitHub read-only. Tidak ada tes provider atau tindakan GitHub otomatis.
