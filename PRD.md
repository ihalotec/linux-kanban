# Product Requirements Document (PRD)
## Linux Kanban

| Field | Detail |
|---|---|
| Versi | 0.2 |
| Tanggal | 5 Desember 2026 |
| Status | Draft untuk review |
| Platform awal | Desktop Linux x86_64 |
| Acuan | [BRD](BRD.md) · [Desain database](DATABASE.md) · [Engineering RFC](ENGINEERING.md) · [UAT](UAT.md) |

## Riwayat revisi

| Versi | Tanggal | Perubahan |
|---|---|---|
| 0.1 | 5 Desember 2026 | Fondasi produk, fitur, dan UAT awal. |
| 0.2 | 5 Desember 2026 | Memisahkan hasil M0a dari target M0b/M0c, memperjelas kriteria penerimaan dan sumber status GitHub. |

## 1. Ringkasan

Linux Kanban adalah aplikasi desktop native Rust untuk mengatur pekerjaan pribadi dan menelusuri perubahan secara offline. Board dan inspector **Details / History / Checks** mengambil inspirasi interaksi OpenBoard, bukan menyalin aplikasi atau melakukan port SwiftUI. Home lintas proyek membantu menjawab: apa yang perlu tindakan, apa yang sudah dilakukan, dan siapa yang perlu bertindak.

Aplikasi ini terpisah dari Standboard dan situs privat Kanban Dot. Keduanya tidak diubah oleh proyek ini. Versi awal tidak menggantikan scheduler cloud atau menjanjikan pemantauan ketika aplikasi desktop mati.

## 2. Tujuan dan tolok ukur

| Target | Ukuran kelulusan | Tahap |
|---|---|---|
| Operasi utama offline | Buat dan pindah kartu tanpa jaringan; setelah dibuka ulang, ID, posisi, lane, dan riwayat tetap sama. | M0b melalui API Rust, M0c melalui UI |
| Penyimpanan atomik | Semua skenario mutasi yang dinyatakan sukses mempunyai satu event yang sesuai; no-op dan mutasi gagal tidak menambah event. | M0b; cakupan diperluas di M1 |
| Desktop native yang bisa dipakai | UAT input, fokus, pointer, clipboard, scroll, dan skala 100%/150% lulus di Wayland Debian/labwc dan X11. | M0c |
| Arsip dan ekspor yang dapat digunakan | Arsip/pemulihan tidak menghapus riwayat; ekspor berversi, tanpa kredensial, mempertahankan ID yang berbeda. | M1 |
| Bukti CI yang tidak menyesatkan | Fixture mencakup check hijau yang benar-benar berjalan, skipped, stale karena head/base berubah, dan refresh gagal. Tidak ada salah indikator lulus. | M2 |

Performa belum memiliki ambang yang disetujui. Pada M0c, rekam cold start, idle CPU/RSS, dan latensi interaksi dengan 500 kartu di mesin referensi; simpan konfigurasi dan hasil agar pengukuran dapat diulang.

## 3. Pengguna dan peran

- **Owner** mengelola proyek dan kartu, memeriksa bukti, dan menentukan tindakan berikutnya.
- **Maintainer dan QA** meninjau desain, perubahan dan bukti pemeriksaan. Ini peran dalam alur pengembangan, bukan akun bersama di aplikasi.
- **Agent lokal** baru dipertimbangkan setelah M1 melalui antarmuka terbatas. Bukan aktor yang dapat merge atau mengubah GitHub.

Asumsi: instalasi single-user dan data UAT sintetis. Jika perlu kolaborasi multi-user, akses dan sinkronisasi memerlukan desain terpisah.

## 4. Cakupan fitur per milestone

| Tahap | Cakupan | Bukti atau gate |
|---|---|---|
| M0a · Board core | Tiga lane prototipe (`Todo`, `Doing`, `Done`), ID kartu stabil, pindah/reorder dan riwayat move dalam memori. Migrasi SQLite awal terpisah. | [Draft PR #2](https://github.com/ihalotec/linux-kanban/pull/2), [Actions](https://github.com/ihalotec/linux-kanban/actions/runs/47520637409): fmt, Clippy, 2 tes Rust, 3 tes SQLite standalone, dan build lulus pada Rust 1.85.1. Belum merge, belum ada adapter Rust atau aplikasi desktop. |
| M0b · Penyimpanan | Hubungkan command Rust ke SQLite, validasi ID dan isolasi proyek, mutasi + event dalam satu transaksi. | Uji melalui API Rust dengan DB sementara: simpan, pindah, buka ulang, reject lintas proyek dan rollback saat insert event gagal. |
| M0c · Desktop spike | Board native tiga lane dan History. Satu command untuk perpindahan dari keyboard atau drag. | Build graph GPUI/toolchain yang dipin; uji Wayland dan X11 secara terpisah, serta uji reopen melalui UI. Build headless bukan bukti UAT desktop. |
| M1 · Workspace lokal | Lima status, tampilan per proyek, History lebih lengkap, Home/Needs Attention, arsip/pulih, ekspor JSON. | Preferensi UI tidak mengubah status; penyimpanan dan ekspor diperiksa dengan fixture tertaut UAT. |
| M2 · GitHub read-only | Kartu tertaut issue/PR; Checks menampilkan snapshot dan tautan bukti; Home dapat menunjukkan status tunggu CI. | Tidak ada mutasi GitHub. Sumber tidak tersedia tidak mengubah status kerja; fixture freshness dan deduplikasi lulus. |

Bukti M0a menunjuk head `6b7a76209b57126d8c826e6647d6d527e331a4fd`, base `5a446578ef7d371ccbd49e244bac481c7deec1c5`, dan checkout merge yang diuji `f9a35ed797e37c7f16151ef15760e3b741e80b17`. Ini bukti untuk kandidat tersebut, bukan untuk commit berikutnya atau keseluruhan rilis.

## 5. User stories dan persyaratan fungsional

| ID | Kebutuhan | Kriteria penerimaan | Tahap |
|---|---|---|---|
| FR-01 | Sebagai owner, buat proyek dan kartu offline. | Kartu dengan judul valid tersedia setelah aplikasi dibuka ulang. Judul kosong ditolak tanpa perubahan data. | Storage M0b; UI M0c |
| FR-02 | Pindah kartu dengan mouse atau keyboard. | Drag dan keyboard menghasilkan lane dan urutan akhir yang sama; hasil bertahan setelah restart. | M0b/M0c · UAT-01, UAT-03 |
| FR-03 | Pilih proyek dan kolom yang ditampilkan. | Preferensi bertahan per proyek. Sembunyikan/tampilkan kolom tidak memindah kartu atau membuat riwayat mutasi kartu. | M1 · UAT-04 |
| FR-04 | Lihat alasan kartu berubah. | History menampilkan aktor, waktu, perubahan dan ID yang tetap sama ketika judul atau posisi berubah. | Move M0b/M0c; cakupan lengkap M1 |
| FR-05 | Temukan pekerjaan yang perlu tindakan. | Home membedakan tindakan owner dan sedang ditangani; setelah M2, juga menunggu CI. Tampilkan langkah berikutnya dan sumber bila tersedia. | M1/M2 |
| FR-06 | Arsipkan dan pulihkan kartu tanpa kehilangan riwayat. | Arsip menyembunyikan kartu dari tampilan aktif; pemulihan memakai ID yang sama dan mempertahankan riwayat. Tidak ada hard-delete di UI. | M1 · UAT-04 |
| FR-07 | Lihat bukti CI untuk perubahan yang benar. | Checks menampilkan repo, PR head, base, checkout yang diuji, workflow/run/attempt, hasil langkah yang dipersyaratkan, waktu, dan tautan. Jika bukti tidak tersedia, tampilkan sebagai belum terverifikasi, skipped, atau stale sesuai sebab. | M2 · UAT-06/07 |
| FR-08 | Ekspor data lokal secara portabel. | JSON mencantumkan versi skema, tidak membawa secret, dan menyimpan ID sebagai string desimal menurut kontrak database. Dua ID berurutan di atas batas presisi angka JavaScript tetap berbeda. Snapshot sumber dapat dikecualikan. | M1 · UAT-05 |

## 6. Persyaratan nonfungsional

- Startup offline tanpa telemetry atau akun wajib. SQLite tidak mengunci render loop.
- Native Linux x86_64 lebih dulu; uji desktop pada Wayland Debian/labwc dan X11, termasuk skala 100% dan 150% (UAT-02).
- GitHub CI biasa bersifat provider-free, memakai izin baca dan tidak memakai secret. Review mengikuti bukti check yang dijalankan pada kandidat yang benar, bukan badge saja.
- Tidak menyimpan token atau raw logs dalam database maupun ekspor. Jalur akses repo privat belum menjadi komitmen; perlu keputusan secret-store terpisah.

## 7. Di luar cakupan

Sinkronisasi tim/perangkat, mobile, hosting cloud untuk aplikasi desktop, port OpenBoard, auto-merge, operasi tulis GitHub, impor/replace pada M0, dan pemantauan ketika desktop mati.

## 8. Keputusan dan pertanyaan terbuka

- `ihalotec/linux-kanban` sudah publik. Belum ada lisensi atau rilis yang disetujui.
- **GPUI adalah kandidat pertama**, bukan toolkit final. Verifikasi versi dan toolchain yang dipin sebelum menguji input/UX. Untuk GPUI 0.2.2, Rust 1.88 hanya batas sintaks yang diketahui, belum jaminan dependency graph dapat dibangun. Uji egui/eframe bila GPUI gagal memenuhi gate setelah sebabnya diisolasi.
- Nama final, lisensi, packaging, dan ambang performa belum diputuskan.

## Appendix: Lifecycle dan pemisahan sumber

To Do → In Progress → Test & Review → Done. **Closed** berarti dihentikan/digantikan, bukan Done; reopen dilakukan secara eksplisit. Arsip adalah properti terpisah dari lifecycle. M0 memakai tiga lane prototipe, bukan implementasi lengkap lifecycle M1.

SQLite adalah sumber status kerja/status kartu. GitHub adalah sumber status issue/PR/CI. Cache memiliki indikator freshness dan tidak menggantikan sumber asli. CI merah atau refresh gagal tidak otomatis memindahkan kartu.
