# Desain database lokal
SQLite · v0.2 · Draft · 5 Desember 2026

## Sumber kebenaran dan skema

SQLite pada perangkat adalah sumber untuk proyek, susunan lane, kartu, dan riwayat. GitHub adalah sumber status issue/PR dan CI; cache lokal hanya menyimpan observasi. Fitur lokal harus dapat dibuka tanpa akun atau jaringan.

| Entitas | Relasi dan aturan | Tahap |
|---|---|---|
| `projects` | Satu proyek punya banyak lane dan kartu | M0 |
| `lanes` | Milik satu proyek; posisi lane unik dalam proyek | M0 |
| `cards` | Milik satu proyek dan tepat satu lane dalam proyek yang sama; posisi dalam lane | M0 |
| `card_events` | Banyak event per kartu; append-only pada API aplikasi, bukan ledger anti-tamper | M0 |
| `view_preferences` | Preferensi tampilan per proyek; mengubah tampilan tidak memindahkan kartu | M1 |
| `github_items`, `card_github_links` | Relasi banyak-ke-banyak; identitas eksternal dari ID repo, tipe, nomor | M2 |
| `check_snapshots` | Snapshot hasil check per item/run/attempt; metadata kandidat dan waktu observasi terpisah | M2 |

[schema.sql](schema.sql) adalah referensi konseptual lama, bukan executable migration atau kontrak storage final. File itu memakai ID teks, tabel M1/M2, dan belum membedakan base/head/checkout. Migrasi operasional pertama dirancang terpisah di [draft #2](https://github.com/ihalotec/linux-kanban/blob/6b7a76209b57126d8c826e6647d6d527e331a4fd/migrations/0001_local_board.sql): empat tabel lokal, SQLite `INTEGER` untuk ID, posisi nonnegatif, FK komposit proyek/lane, dan waktu event integer milidetik. Migrasi tersebut sudah diuji mandiri, belum dipakai oleh aplikasi Rust. Jangan menjalankan skema referensi terhadap database aplikasi.

## Kontrak ID

Rekomendasi M0b: pakai tipe domain dengan konversi terperiksa ke signed `i64` positif untuk ID proyek, lane, kartu, dan event lokal. Core M0a masih menerima `u64`; cegah nilai `0`, nilai di atas `i64::MAX`, dan duplikat sebelum mutasi. Jangan memakai `as i64` untuk konversi. ID stabil tidak berubah saat kartu pindah, diarsipkan, atau dipulihkan. Jangan menggunakan ulang ID dari record yang masih direferensikan.

Pada ekspor JSON M1, encode setiap ID dan referensinya sebagai **string desimal kanonis**, dengan `schema_version`. Ini menjaga `9007199254740992` dan `9007199254740993` tetap berbeda meskipun dibaca di lingkungan JavaScript. [RFC 8259 §6](https://www.rfc-editor.org/rfc/rfc8259#section-6) menjelaskan batas interoperabilitas bilangan bulat JSON. Uji DB round-trip untuk `i64::MAX` dan uji ekspor untuk kedua ID di atas. Jika impor dibuat, validasi tipe string, format `[1-9][0-9]*`, rentang dan relasi sebelum perubahan apa pun; impor/replace tidak termasuk M0 dan tidak perlu untuk ekspor M1.

## Penulisan atomik dan restart

1. Aktifkan dan periksa `PRAGMA foreign_keys=ON` pada setiap koneksi sebelum transaksi. FK komposit `(project_id, lane_id)` menolak kartu lintas proyek, termasuk jika pemanggil melewati UI.
2. Mulai transaksi tulis sebelum membaca ulang posisi otoritatif. Validasi ID kartu dan tujuan, lalu hitung indeks zero-based pada urutan akhir. Tetapkan urutan deterministik dengan `(position,id)`; untuk reorder, tulis ulang lane yang terdampak sampai posisi rapat.
3. Simpan perubahan dan event audit dalam transaksi yang sama. Untuk move, muat ID kartu, lane/posisi asal dan tujuan, aktor bila tersedia, serta waktu UTC epoch ms. Satu no-op tidak menghasilkan event; error SQL atau kegagalan insert event membatalkan semua perubahan.
4. Baca hasil hanya setelah commit sukses. Reopen harus merekonstruksi lane, urutan, dan History yang sama. Arsip M1 menandai `archived_at` tanpa menghapus event. Migrasi berurutan dan transaksional; untuk backup DB aktif gunakan SQLite Backup API, bukan salin file DB sendiri saat WAL aktif.

## Snapshot CI dan ekspor

Rencana M2: deduplikasi menurut item GitHub, run dan attempt; simpan workflow, head PR, base, checkout yang benar-benar diuji, status langkah bernama, waktu fetch dan tautan sumber bila tersedia. Refresh gagal tidak menimpa snapshot terakhir atau menjadi kegagalan CI; tampilkan data terakhir dengan indikator kedaluwarsa. Bukti dari base/head lama bukan kelulusan kandidat sekarang. Jangan simpan token, secret atau log mentah di database maupun ekspor. Penggunaan credential opsional, jika diperlukan pada M2, butuh desain secret store terpisah.
