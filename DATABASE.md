# Database design — SQLite v0.1
Diagram: `projects 1–N lanes; projects 1–N cards; lanes 1–N cards; cards 1–N card_events; cards N–M github_items; github_items 1–N check_snapshots`. Draft [schema.sql](schema.sql).

## Prinsip desain
- Stable ID dibuat aplikasi. Simpan timestamp UTC sebagai integer epoch ms. Gunakan ID repo GitHub yang stabil plus tipe objek dan nomor, bukan URL sebagai identitas. Untuk CI simpan workflow, SHA, run dan attempt; refresh upsert dengan key yang sama, tidak membuat duplikat.
- Gunakan foreign_keys di tiap koneksi. Kartu dan lane harus berasal dari proyek yang sama. Simpan posisi secara deterministik; reindex satu lane saat perlu, dalam transaksi. Gunakan transaksi tunggal untuk move, edit, archive, restore dan event audit. Baca dan tulis melalui core yang sama.
- Arsip memakai archived_at, bukan delete. History append-only di API aplikasi; bukan ledger anti-tamper terhadap akses langsung ke file. Event menyimpan field yang berubah, bukan salinan nilai rahasia.
- Snapshot GitHub read-only; timestamp fetch dan kesesuaian SHA diuji terpisah. Gagal refresh tidak menghapus hasil lama dan bukan kegagalan CI. Jangan simpan token atau raw logs dalam DB/ekspor. Kredensial opsional M2 perlu mekanisme secret-store sebelum integrasi nyata.
- Migrasi transaksional dan berurutan, lalu pencadangan via SQLite backup API; jangan salin file DB aktif sembarangan saat WAL hidup. Ekspor JSON berversi, import divalidasi dulu; replace/import belum diterapkan di M0.
