# Business Requirements Document (BRD)
## Linux Kanban

| Field | Detail |
|---|---|
| Versi | 0.2 |
| Tanggal | 5 Desember 2026 |
| Status | Draft, belum disetujui |
| Cakupan | Workspace Kanban personal, offline-first, dan pemeriksaan bukti GitHub read-only |
| Acuan | [PRD v0.2](PRD.md) · [Desain database](DATABASE.md) · [UAT](UAT.md) |

## Riwayat revisi

| Versi | Tanggal | Perubahan |
|---|---|---|
| 0.1 | 5 Desember 2026 | Konteks, kebutuhan awal, aturan, dan use case. |
| 0.2 | 5 Desember 2026 | Rincian tujuan terukur, baseline implementasi, batas sumber data, dan penerimaan per tahap. |

## 1. Ringkasan eksekutif

Status kartu, tindakan yang dilakukan, dan hasil pengujian GitHub bisa tersebar. Pemilik proyek harus membuka board, PR, dan runner secara terpisah; sulit membedakan pekerjaan yang selesai, draft yang belum direview, atau check hijau untuk commit lama.

Linux Kanban menyediakan workspace lokal untuk mencatat status dan riwayat, diikuti tampilan bukti GitHub yang tidak menimpa status lokal. Produk ini bukan pengganti stand-up Standboard, dashboard privat Kanban Dot, atau pemantauan cloud yang tetap berjalan saat perangkat mati.

## 2. Tujuan bisnis

| ID | Tujuan | Tolok ukur penerimaan |
|---|---|---|
| BO-01 | Pekerjaan tetap dapat diatur offline. | Semua skenario buat/pindah/buka ulang pada fixture M0 selesai tanpa jaringan. |
| BO-02 | Keputusan dapat ditelusuri. | Setiap mutasi sukses yang dicakup UAT punya satu event yang sesuai; kegagalan dan no-op tidak menambah event. |
| BO-03 | Kartu dan bukti CI tidak tertukar. | Tidak ada indikator Passed di fixture skipped, stale, atau bukti wajib yang tidak dijalankan. |
| BO-04 | Prioritas tindakan terlihat. | Untuk setiap contoh di Needs Attention, pengguna dapat melihat penanggung jawab atau pihak yang ditunggu, langkah berikutnya, dan sumber jika tersedia. |
| BO-05 | Data dapat dipulihkan atau dipindah. | Seluruh kartu sintetis dalam ekspor memiliki ID unik yang tetap utuh; arsip/pemulihan tidak menghapus riwayat. |

## 3. Pemangku kepentingan

| Pihak | Tanggung jawab |
|---|---|
| Owner | Menentukan cakupan, prioritas, keputusan publikasi dan eskalasi; menjalankan atau menyetujui UAT. |
| Maintainer | Menerapkan perubahan dan menyertakan bukti untuk perubahan yang diperiksa. |
| QA | Memverifikasi hasil fungsional, pemulihan, dan ketepatan bukti CI. |

Versi awal single-user. Peran tersebut tidak menyiratkan akun, undangan, atau izin multi-user di aplikasi.

## 4. As-Is

Aktivitas dapat terlihat di GitHub atau dalam catatan tanpa kartu yang menunjukkan langkah berikutnya. Sebaliknya, sebuah kartu bisa mengarah ke hasil check lama. Baseline aplikasi saat ini masih [draft M0a](https://github.com/ihalotec/linux-kanban/pull/2): board Rust dalam memori serta tes migrasi SQLite secara terpisah. Tidak ada app desktop atau penyimpanan Rust terintegrasi yang siap UAT.

## 5. To-Be

1. Owner membuka workspace offline dan memilih proyek atau melihat pekerjaan yang perlu tindakan.
2. Owner memindah atau memperbarui kartu; UI menampilkan hasil hanya setelah operasi tersimpan, bersama event riwayat.
3. Mulai M2, owner membuka Checks untuk melihat bukti GitHub terbaru yang cocok dengan kandidat. Bukti yang tidak cocok, tidak lengkap, atau tidak segar ditandai, bukan menggantikan status kerja.
4. Owner dapat membuka sumber GitHub untuk menindaklanjuti. Aplikasi tidak membuat PR, menjalankan workflow, atau melakukan merge.

## 6. Kebutuhan bisnis

| ID | Kebutuhan | Jejak |
|---|---|---|
| BR-01 | Sistem menampilkan status dan riwayat menggunakan identitas kartu yang stabil agar perubahan dapat ditelusuri. | FR-01/02/04 |
| BR-02 | Sistem menyimpan data lokal dan menyediakan ekspor agar pekerjaan dapat berjalan offline dan dipindahkan tanpa kehilangan identitas. | FR-01/08 |
| BR-03 | Sistem memisahkan status kerja dari bukti sumber agar check lama, belum jalan, atau dilewati tidak dibaca sebagai hasil lulus. | FR-07 |
| BR-04 | Sistem menunjukkan siapa atau apa yang ditunggu agar owner dapat melihat tindakan berikutnya tanpa mencari di beberapa tempat. | FR-05/07 |
| BR-05 | Sistem mempertahankan arsip dan riwayat agar penutupan atau pengarsipan tidak menghapus jejak. | FR-04/06 |

## 7. Aturan bisnis

- **Done** bukan **Closed**; penutupan dapat dibuka kembali secara eksplisit. **Arsip** bukan status penyelesaian.
- **Skipped** bukan **Passed**. Check wajib yang tidak berjalan atau SHA yang tidak cocok bukan bukti kelulusan kandidat.
- **SQLite lokal** menentukan status kerja. **GitHub** menentukan status issue/PR/CI. Kegagalan refresh bukan kegagalan CI; snapshot terakhir dapat terlihat dengan label yang jelas.
- **Tindakan** dan **hasil** dibedakan. Mutasi dan event audit commit bersama. Jika operasi gagal, perubahan dan event tidak tersimpan. No-op tidak menambah event.
- **Tidak ada** perubahan GitHub otomatis, tenant bersama, atau sinkronisasi antarperangkat pada scope ini.

## 8. Use Cases

### UC-01 · Pindah kartu secara offline

- **Aktor:** Owner. **Prasyarat:** proyek, lane, dan kartu tersedia lokal.
- **Alur utama:** pilih kartu; pindah via keyboard atau drag; simpan lane, urutan, dan event; tampilkan hasil pada board serta History.
- **Alternatif:** pada M1, arsipkan lalu pulihkan; identitas dan riwayat tetap utuh.
- **Pengecualian:** posisi tidak sah atau transaksi gagal; kartu tetap di tempat semula, tidak ada event baru, dan pesan kesalahan ditampilkan.
- **Pascakondisi:** perubahan yang sukses tetap ada setelah dibuka ulang.

### UC-02 · Verifikasi check kandidat PR

- **Aktor:** Owner atau QA menggunakan workspace. **Prasyarat:** M2 tersedia dan kartu tertaut pada PR.
- **Alur utama:** buka Checks; periksa head/base, checkout, run/attempt dan langkah wajib; buka sumber bila perlu.
- **Alternatif:** tidak ada jaringan; pertahankan snapshot terakhir dengan label stale bila tersedia.
- **Pengecualian:** check skipped, checkout tidak dapat dibuktikan, atau head/base tidak cocok; jangan tampilkan Passed sebagai hasil kandidat saat ini.
- **Pascakondisi:** status kartu lokal tetap, dan status verifikasi dapat dijelaskan dari sumbernya.

## 9. Data

Proyek, lane, kartu, event, preferensi tampilan, relasi issue/PR, dan metadata snapshot check. ID stabil dipertahankan setelah perubahan judul, pemindahan dan ekspor. Rahasia dan raw logs dikecualikan dari database dan ekspor; rincian representasi ada di [desain database](DATABASE.md).

## 10. Pelaporan

Needs Attention menampilkan konteks proyek, langkah berikutnya, penanggung jawab atau pihak yang ditunggu, waktu, dan sumber bila tersedia. Tidak ada telemetry atau kebutuhan pelaporan analytics pengguna.

## 11. Kendala dan asumsi

Single-user, Linux x86_64, UAT awal menggunakan data sintetis. Repo publik tidak berarti workspace lokal menjadi publik. Akses GitHub privat, packaging, lisensi, dan rilis bukan komitmen dari draft ini.

## 12. Risiko dan mitigasi

| Risiko | Mitigasi |
|---|---|
| Toolchain atau backend Linux tidak cocok. | Verifikasi kombinasi GPUI/Rust yang dipin; pisahkan hasil build dari uji launch dan input Wayland/X11. |
| Data berubah tanpa riwayat yang cocok. | Satu transaksi, uji rollback melalui adapter Rust, dan uji reopen. |
| Check salah dikaitkan dengan revisi. | Simpan head/base serta checkout yang diuji secara terpisah; verifikasi langkah wajib dan tandai bukti stale. |
| ID berubah saat dibuka di tool lain. | Tetapkan representasi ID yang konsisten di SQLite/Rust dan simpan ID JSON sebagai string. |
| Board lokal disangka menggantikan pemantauan cloud. | Nyatakan status aplikasi dan batas refresh desktop; jangan klaim kedua board tersinkron. |

## 13. Penerimaan bisnis

- **M0a:** bukti core/migrasi standalone tercatat pada kandidat draft, tidak diperlakukan sebagai hasil UAT produk.
- **M0b/M0c:** UAT-03/08/09 lulus melalui adapter Rust pada M0b. Pada M0c, UAT-01 lulus dari UI dan UAT-02 dibuktikan pada dua sesi desktop target.
- **M1:** UAT-04/05 lulus; Home membedakan pekerjaan owner dari yang sedang ditangani.
- **M2:** UAT-06/07 lulus, Home membedakan menunggu CI, dan tidak ada operasi tulis ke GitHub.

## 14. Glosarium

- **Event audit:** catatan domain yang menjelaskan perubahan yang berhasil disimpan, bukan ledger anti-tamper.
- **Snapshot:** hasil baca GitHub yang disimpan dengan waktu pengamatan.
- **Stale:** bukti belum diperbarui atau tidak lagi cocok dengan kandidat saat ini.
- **Check wajib:** pemeriksaan yang harus benar-benar dijalankan dan sukses untuk menyatakan kandidat lulus.
