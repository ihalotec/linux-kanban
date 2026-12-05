# PRD — Linux Kanban
Versi 0.1 · 5 Desember 2026 · Draft review · Revisi awal

## 1. Ringkasan
Desktop Kanban Linux yang tetap bekerja offline. Utamakan menjawab tiga pertanyaan: apa yang gagal, apa yang sudah dilakukan, siapa yang perlu bertindak. Gunakan board, inspector Details/History/Checks, dan Home lintas proyek. Kanban Dot dan pemantauan cloud tetap independen.

## 2. Tujuan dan tolok ukur
- Bisa membuat, memindah, dan membuka riwayat kartu tanpa akun dan tanpa jaringan.
- Semua langkah UAT M0 lulus pada Wayland dan X11 sebelum toolkit dikunci.
- M1: 100% perubahan lokal yang sukses menyimpan peristiwa audit; kegagalan transaksi tidak menghasilkan status maupun riwayat parsial.
- Target performa belum dikunci: rekam waktu cold start, idle CPU/RSS, dan latensi interaksi pada mesin referensi dengan 500 kartu.

## 3. Pengguna
Pemilik proyek mengatur backlog dan memeriksa bukti CI. Maintainer meninjau perubahan. Agent lokal hanya masuk setelah M1, melalui antarmuka terbatas; bukan aktor yang berhak merge.

## 4. Persyaratan dan user stories
| ID | Kebutuhan pengguna | Lulus bila |
|---|---|---|
| FR-01 | Sebagai owner, buat proyek dan kartu lokal | Board offline menyimpan kartu setelah restart |
| FR-02 | Saya ingin memindah kartu dengan mouse atau keyboard | Posisi dan lane bertahan setelah restart; keduanya memakai command yang sama |
| FR-03 | Saya ingin pilih proyek dan kolom yang ditampilkan | Filter tidak mengubah status; tiap proyek menyimpan preferensinya |
| FR-04 | Saya ingin tahu alasan kartu berubah | Inspector menunjukkan actor, waktu, perubahan, dan ID stabil |
| FR-05 | Saya ingin mencari hal yang perlu tindakan | Home membedakan owner action, sedang ditangani, dan menunggu CI |
| FR-06 | Saya ingin arsip dan pemulihan yang aman | Kartu bisa dipulihkan, history tetap ada, tanpa hard-delete UI |
| FR-07 | Saya ingin tahu bukti CI yang benar | M2: Checks menampilkan repo, SHA, run/attempt, hasil, freshness; skipped/stale tidak hijau |
| FR-08 | Saya ingin data mudah diekspor | M1: JSON bertanda schema version; tanpa secret, data sumber read-only boleh dikecualikan |

## 5. Lifecycle
To Do → In Progress → Test & Review → Done. Closed menandai dihentikan/digantikan tanpa menyatakan selesai; dapat dibuka kembali secara eksplisit. Arsip terpisah dari status. Hasil CI merah tidak otomatis memindahkan status kartu.

## 6. NFR dan batasan
Linux x86_64 dulu; uji keyboard, skala 100%/150%, pointer, dan startup pada Wayland (Debian/labwc) serta X11. Operasi SQLite tidak mengunci render loop. Startup offline tanpa telemetry atau akun wajib. M0: 3 lane dan fixture sintetis. M1: lima status, filter, history, arsip/export. M2: GitHub read-only dan indikator stale. Di luar scope: team sync, auto-merge, mobile, cloud hosting, fork OpenBoard, dan menjanjikan polling saat desktop mati.

## 7. Keputusan terbuka
GPUI adalah kandidat pertama, bukan keputusan final. Egui/eframe jika UX dasar, driver target, atau penggunaan resource tidak lolos. Nama final, lisensi, skema packaging, dan ambang kinerja disepakati setelah spike.
