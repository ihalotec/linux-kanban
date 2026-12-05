# Linux Kanban

Aplikasi desktop Linux mandiri untuk mengelola pekerjaan dan memeriksa bukti CI. Core ditulis dalam Rust; aplikasi desktop dirancang dalam Rust dengan penyimpanan lokal. Pola interaksi terinspirasi [OpenBoard](https://github.com/igorsyrbu/openboard), tetapi ini bukan fork, port SwiftUI, atau pengganti Kanban Dot dan Standboard.

Dokumen v0.2 · Draft · Repo publik `ihalotec/linux-kanban`; lisensi proyek belum diputuskan.

## Mulai dari sini

- [PRD](PRD.md) dan [BRD](BRD.md): kebutuhan, ruang lingkup, dan definisi selesai.
- [Arsitektur dan workflow](ENGINEERING.md): komponen, evaluasi GPUI, dan bukti CI.
- [Desain database](DATABASE.md): kontrak penyimpanan, transaksi, serta batas ekspor. [schema.sql](schema.sql) adalah referensi konseptual, bukan migrasi untuk dijalankan.
- [UAT dan backlog](UAT.md): skenario penerimaan dan urutan pekerjaan.
- [Ringkasan revisi](change-summary.md).

## Status yang bisa diverifikasi

[Draft PR #1](https://github.com/ihalotec/linux-kanban/pull/1) memuat dokumen. [Draft PR #2](https://github.com/ihalotec/linux-kanban/pull/2) memuat core Rust in-memory dan migrasi SQLite yang diuji terpisah. [CI #2](https://github.com/ihalotec/linux-kanban/actions/runs/47520637409) lulus untuk versi yang diuji; belum ada adapter Rust–SQLite, aplikasi GPUI, atau rilis. Berikutnya: hubungkan dan uji penyimpanan, lalu buktikan build serta interaksi desktop pada Wayland dan X11.
