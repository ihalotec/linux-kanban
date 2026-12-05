# BRD — Linux Kanban
Versi 0.1 · 5 Desember 2026 · Draft review · Revisi awal

## Ringkasan dan tujuan
Saat ini bukti GitHub, catatan tindakan, dan status dashboard bisa tersebar. Tujuannya adalah satu workspace pribadi yang dapat digunakan offline, dan memperlihatkan perbedaan antara hasil sumber dan tindak lanjut manusia/agent. Bukan pengganti dashboard cloud.

## Pemangku kepentingan dan alur
Owner menentukan scope, publikasi dan langkah eskalasi. Maintainer menyusun perubahan; QA memverifikasi bukti. Saat ini pengguna perlu buka board, PR dan runner secara terpisah. Pada alur baru, pilih kartu, cek History/Checks, lalu buka sumber GitHub jika diperlukan.

## Kebutuhan bisnis
| ID | Kebutuhan | Outcome |
|---|---|---|
| BR-01 | Sistem menampilkan status dan riwayat berdasar item stabil | Pekerjaan dapat ditelusuri tanpa menebak |
| BR-02 | Sistem menyimpan data lokal dan menyediakan ekspor | Pekerjaan tetap berjalan offline dan dapat dipindah |
| BR-03 | Sistem memisahkan status kerja dari status sumber | Badge hijau/kedaluwarsa tidak disalahartikan |
| BR-04 | Sistem menandai siapa yang perlu bertindak | Owner tidak perlu menanyakan setiap kegagalan |
| BR-05 | Sistem mempertahankan arsip dan bukti tindakan | Penutupan tidak menghapus jejak |

## Aturan bisnis
- **Done** bukan **Closed**; **Skipped** bukan **Passed**.
- **SQLite lokal** adalah sumber status kerja. **GitHub** adalah sumber status issue/PR/CI; cache tidak mengambil alih otoritas sumber.
- **Tindakan** dan **hasil** dicatat sebagai kejadian terpisah; tidak ada tindakan tercatat jika transaksi gagal.
- **Tenant bersama** dan sinkronisasi antarperangkat tidak termasuk versi awal.

## Use case
UC-01, owner membuka proyek offline, memindahkan kartu dan melihat riwayat. Prasyarat: proyek dan kartu sudah ada. Alur: pilih kartu, pindah via keyboard atau drag, simpan atomik, tampilkan perubahan. Alternatif: arsipkan lalu pulihkan. Pengecualian: storage gagal, kartu tetap di posisi awal dan error tampil. Pascakondisi: perubahan sukses dapat diaudit setelah restart.
UC-02, owner memeriksa CI di Checks. Prasyarat: kartu tertaut PR. Alur: baca snapshot terbaru dan buka tautan sumber. Alternatif: tidak ada jaringan, snapshot berlabel stale. Pengecualian: run skipped atau SHA tidak cocok, UI tidak menampilkan lulus.

## Data, pelaporan, dan penerimaan
Data: proyek, lane, kartu, audit, dan snapshot CI terbatas. Laporan: Needs Attention per proyek dengan next action, owner, timestamp dan sumber. Tanpa analytics pengguna atau penyimpanan log mentah. Risiko driver Linux dan API GPUI yang berubah ditangani dengan spike dan pin versi. Lulus bila UAT lokal dan pembacaan bukti CI sesuai scope milestone. Asumsi: single-user, tidak ada akun cloud dan data awal sintetis.
