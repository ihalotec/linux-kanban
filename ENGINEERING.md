# Desain teknis dan workflow GitHub
RFC 001 · v0.2 · Draft · 5 Desember 2026

## Keputusan arsitektur

Bangun aplikasi desktop Rust sendiri di `ihalotec/linux-kanban`. Gunakan pola papan dan inspector OpenBoard sebagai referensi UX, bukan sumber kode atau aset. Tidak ada ketergantungan pada Standboard, Kanban Dot, akun cloud, atau koneksi GitHub untuk mengelola kartu lokal.

| Komponen | Tanggung jawab | Status |
|---|---|---|
| Board core | Model, ID, validasi dan aturan urutan; tidak mengenal UI atau GitHub | M0a draft: tiga lane, tambah/pindah/reorder, riwayat perpindahan in-memory |
| SQLite adapter | Migrasi operasional, transaksi, dan pemulihan state setelah restart | M0a hanya migrasi serta tes SQL mandiri; adapter Rust direncanakan pada M0b |
| Desktop | Papan, navigasi keyboard, drag, inspector History dan tampilan error | M0c, belum ada; GPUI kandidat pertama |
| GitHub adapter | Baca issue/PR dan bukti CI ke snapshot terpisah | M2, belum ada; tanpa operasi tulis |

UI mengirim command yang sama untuk drag maupun keyboard. Core memvalidasi input dan adapter memuat state otoritatif, menghitung perubahan, lalu menyimpan posisi dan event dalam satu transaksi. Jalankan I/O di luar render loop; perbarui state tampilan hanya setelah commit sukses. Pada kegagalan, tampilkan alasan yang bisa ditindaklanjuti dan pertahankan data terakhir yang sudah tersimpan. [Desain database](DATABASE.md) merinci batas transaksi.

## Milestone dan kriteria berhenti

- **M0a, baseline saat ini.** Draft #2 hanya menguji core tanpa GUI dan invariants SQLite secara terpisah. Tidak dianggap sebagai persistensi end-to-end atau penerimaan desktop.
- **M0b, penyimpanan.** Sambungkan command Rust ke SQLite menggunakan tipe ID yang sama di batas penyimpanan. Uji tambah, move dan reorder melalui Rust; buktikan state dan event konsisten setelah reopen, serta rollback ketika event gagal disimpan.
- **M0c, desktop spike.** Buat satu jendela offline, tiga lane (`To Do`, `In Progress`, `Done`), tambah/pindah kartu, dan History. Gunakan adapter M0b untuk pembuktian restart. Pisahkan bukti build dari bukti interaksi desktop.
- **M1, alur kerja lokal.** Lengkapi `Test & Review`, `Closed`, filter proyek dan visibilitas kolom, Home/Needs Attention, arsip/pemulihan, serta ekspor berversi. `Closed` bukan arsip dan bukan `Done`.
- **M2, bukti GitHub read-only.** Hubungkan kartu ke issue/PR dan tampilkan status sumber, recency, serta bukti CI di Checks. Tidak memicu workflow, mengubah status kartu, atau mengambil keputusan merge dari snapshot.

## GPUI terlebih dahulu, egui/eframe jika diperlukan

Uji versi crate atau revisi GPUI, toolchain Rust, dan lockfile sebagai satu unit. Core #2 lulus pada Rust **1.85.1**; itu bukan pin kompatibel untuk GPUI 0.2.2. Sumber [GPUI 0.2.2](https://docs.rs/crate/gpui/0.2.2/source/src/app.rs) memakai let-chain pada [edition 2024](https://docs.rs/crate/gpui/0.2.2/source/Cargo.toml), yang baru stabil pada [Rust 1.88](https://blog.rust-lang.org/2025/06/26/Rust-1.88.0/#let-chains). Angka 1.88 hanya batas sintaks, bukan versi minimum untuk seluruh dependency graph. Rekam `rustc -Vv`, revisi GPUI, lockfile, dan hasil build terkunci sebelum menyimpulkan kompatibilitas. Jangan mengubah pin core hanya untuk mengantisipasi spike.

Uji terpisah pada Linux x86_64: Debian/labwc Wayland secara native dan sesi X11, masing-masing pada skala 100% dan 150%. Gunakan fixture 500 kartu dan rekam first window, waktu cold start, idle CPU/RSS dan latensi reorder pada mesin yang dicatat. Verifikasi focus, keyboard, clipboard, scroll, drag, dan restart. Build headless tidak membuktikan startup maupun interaksi GUI. Ambang performa belum disetujui; baseline ini dipakai untuk membandingkan GPUI dan egui/eframe bila GPUI tidak memenuhi kebutuhan build atau UX target.

## CI, review dan keterlacakan

1. Repositori sudah publik; draft dokumen dan kode tetap terpisah. Lisensi adalah keputusan owner. Tidak memasang GitHub App, mengaktifkan fitur berbayar, menaruh secret, atau menyiapkan rilis dalam fase ini.
2. Pakai GitHub-hosted CI dengan `contents: read`, tanpa credential persist dan tanpa `pull_request_target` untuk menjalankan kode PR. Verifikasi format, Clippy dengan warnings sebagai error, tes Rust, tes SQLite dan build. Jalur dokumen tidak mengklaim build aplikasi bila tidak dijalankan.
3. Simpan identitas repo, nomor PR, **head SHA PR**, **base SHA saat diuji**, **checkout SHA aktual** (dapat berupa synthetic merge commit), run/attempt, dan hasil langkah bernama. Hanya tampilkan lulus pada kandidat bila tahap yang diwajibkan benar-benar berjalan dan lulus. Head yang sama dengan base baru, checkout yang tidak sesuai, langkah terlewat, dan tebak SHA dari kesimpulan workflow bukan bukti lulus.
4. Review terakhir dilakukan dengan GPT‑6.2 Sol High bila tersedia. Tulis reviewer, model yang benar-benar dipakai, temuan, dan bukti untuk head yang direview. Target ≥90/100 dan tanpa blocker, maksimum tiga putaran termasuk review pertama. Bila tidak tercapai, tahan PR. Copilot tidak menjadi syarat untuk dokumen. Tidak menyalakan review berbayar, mengubah aturan repo, atau auto-merge.
5. Bukti M0a: [draft #2](https://github.com/ihalotec/linux-kanban/pull/2), head `6b7a76209b57126d8c826e6647d6d527e331a4fd`, base `5a446578ef7d371ccbd49e244bac481c7deec1c5`, checkout `f9a35ed797e37c7f16151ef15760e3b741e80b17`. [Run 47520637409](https://github.com/ihalotec/linux-kanban/actions/runs/47520637409) menjalankan pencatatan checkout, format, Clippy, dua tes Rust, tiga tes SQLite mandiri, dan build. M0b dan M0c belum teruji.
