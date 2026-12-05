# Arsitektur dan workflow GitHub — RFC 001 (Draft)
## Arsitektur
Cargo workspace: `board-core` (model dan commands tanpa GUI), `board-sqlite` (storage/migrations), `board-desktop` (GPUI), `board-github` nanti (adapter read-only). UI → command core → transaction storage → event + hasil → view. Adapter GitHub mengisi snapshot terpisah. CLI/MCP lokal mungkin setelah M2; tidak ada operasi merge atau delete permanen. Jangan ambil kode OpenBoard kecuali memang diperlukan dan lisensi/notices diperiksa.

## Keputusan GPUI
Bikin spike yang sama: 3 kolom, drag dan keyboard, History, restart. Pin Rust dan toolkit lewat rust-toolchain dan Cargo.lock. Gates: Wayland Debian/labwc dan X11, DPI 100/150%, keyboard focus, clipboard, scroll, idle CPU/RSS dan startup dengan dataset sama. Deviasi dicatat; fallback egui/eframe hanya jika GPUI tidak memenuhi kebutuhan target. Build headless tidak dianggap tes GUI.

## Setup repo
1. Buat repo privat ihalotec/linux-kanban (nama kerja), init README minimal. Tidak memindahkan Standboard/Luma.
2. Branch docs/foundation dan draft PR dokumen. Tambahkan template PR/issue setelah PR pertama di-review; dokumentasikan lisensi sebagai keputusan owner.
3. PR M0: cargo fmt --all -- --check; cargo clippy --locked --workspace --all-targets -- -D warnings; cargo test --locked --workspace; cargo build --locked --workspace. CI yang hanya berisi dokumentasi tidak perlu menyatakan build Rust lulus. CI tidak butuh secret, izin contents read, jangan jalankan kode PR tak tepercaya dengan pull_request_target.
4. Cek bahwa job yang diwajibkan benar-benar berjalan pada SHA kandidat. Minta Copilot secara manual hanya jika akun/repo eligible dan kuotanya sesuai; jangan aktifkan automatic reviews atau paid overage. Gunakan masukan Copilot sebagai review pertama, bukan bukti tunggal. Final review Sol High lewat Dot sesuai gate yang dipakai Standboard: CI hijau, minimal 90, tanpa blocker, maksimum tiga putaran, merge hanya jika diizinkan. Catat model yang benar-benar dipakai.
5. Rilis tunduk pada uji desktop nyata; belum ada release, aturan branch atau instalasi app yang otomatis dibuat.
