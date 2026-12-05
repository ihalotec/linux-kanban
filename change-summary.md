# Ringkasan perubahan · Linux Kanban v0.2

- PRD/BRD v0.1 menyatukan fondasi produk dan penerimaan awal. v0.2 memisahkan M0a (core Rust dan migrasi SQLite diuji terpisah di draft PR #2), M0b (adapter Rust/SQLite), dan M0c (spike desktop).
- Mempertahankan FR-01–FR-08, BR-01–BR-05, serta jejak UAT-01–UAT-07. Menambahkan penerimaan yang dapat diperiksa untuk rollback, reopen, isolasi proyek, dan ekspor ID.
- Menetapkan pemisahan bukti GitHub antara PR head, base, checkout yang diuji, run/attempt, dan langkah wajib. Status skipped atau stale tidak menjadi Passed.
- Menyelaraskan status repo publik tanpa menyatakan lisensi atau rilis sudah disetujui. Produk desktop tidak mengganti Standboard, situs Kanban Dot, atau pemantauan cloud.
- Memperjelas GPUI sebagai kandidat pertama, verifikasi build sebelum uji Wayland/X11, dan egui/eframe sebagai kandidat fallback. Tidak ada klaim bahwa desktop atau integrasi Rust/SQLite sudah berjalan.
