# Rehat

Layar istirahat malam untuk Windows, ditulis dengan Rust dan Win32.

![Tampilan Rehat](tampilan.png)

**Unduh:** [Rehat.exe](https://github.com/rayaamrullah/rehat/raw/main/unduh/Rehat.exe)

Baru diuji di emulator Windows (Wine), belum di Windows asli.

- `Rehat.exe`: pengaturan
- `Rehat.exe /contoh`: melihat layar blokir (Esc untuk keluar)
- `Rehat.exe /jaga`: penjaga, dijalankan otomatis oleh Task Scheduler dan saat login

Data ada di `%LOCALAPPDATA%\Rehat`: `data.txt` (pengaturan) dan `catatan.tsv` (riwayat alasan).

## Mengubah aturan
Durasi, waktu tunggu, dan jatah ada di `src/logika.rs`. Teks dan tata letak di `src/tampilan.rs`. Warna di `src/gambar.rs`.

## Build
Butuh Rust dengan target `x86_64-pc-windows-gnu` dan MinGW (untuk `gcc` dan `windres`):

    cargo build --release --target x86_64-pc-windows-gnu

Berkas exe yang dikirim dibangun dengan Rust 1.85 dari Linux; build langsung di Windows belum dicoba.
