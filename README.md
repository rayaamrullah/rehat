<div align="center">

<img src="docs/ikon.png" width="96" alt="Ikon Rehat">

# Rehat

**Laptopmu juga perlu tidur.**

Aplikasi Windows kecil yang menutup layar di malam hari, lalu bertanya: *kenapa harus dibuka?*

[Unduh](https://github.com/rayaamrullah/rehat/releases/latest) · [English](README.en.md)

</div>

![Layar blokir Rehat: bulan bergerak di lintasan dari jam 21.00 ke 04.00](docs/blokir.png)

Bulan di layar bergerak dari jam mulai ke jam selesai, jadi sekilas kelihatan malam sudah sejauh apa. Bentuknya mengikuti fase bulan yang sebenarnya.

## Cara kerjanya

Saat jam istirahat tiba, kamu punya tiga pilihan:

| Pilihan | Yang terjadi |
|---|---|
| **Matikan komputer** | Selalu tersedia |
| **Simpan dulu** | Layar terbuka 5 menit, sekali per malam |
| **Buka blokir** | Tulis alasan, tunggu, baru terbuka |

Makin lama kamu minta, makin lama menunggunya:

| Terbuka | Tunggu dulu | Batas |
|---|---|---|
| 15 menit | 2 menit | |
| 30 menit | 5 menit | |
| 60 menit | 15 menit | Sekali dalam 7 hari |

Alasan terakhirmu ditampilkan lagi setiap kali kamu mau membuka blokir. Membaca "cuma mau cek email sebentar" untuk ketiga kalinya biasanya sudah cukup.

| Tulis alasan | Tunggu |
|---|---|
| ![Layar menulis alasan](docs/alasan.png) | ![Layar hitung mundur](docs/tunggu.png) |

**Mengganti jam juga ada aturannya.** Jadwal yang lebih ketat langsung berlaku. Yang lebih longgar baru berlaku besok.

## Ringan

- Satu berkas exe, sekitar 140 KB, tanpa instalasi dan tanpa akses admin.
- Siang hari tidak berjalan sama sekali. Task Scheduler membukanya 10 menit sebelum jam istirahat.
- Sekitar 16 MB RAM saat layarnya tampil, diukur di Windows lewat GitHub Actions.
- Ditulis dengan Rust (`no_std`) langsung di atas Win32. Tanpa Electron, tanpa .NET.
- Tidak memakai internet. Semua data tersimpan di laptopmu.

## Mulai

<img src="docs/pengaturan.png" width="420" align="right" alt="Jendela pengaturan Rehat">

1. Unduh `Rehat.exe` dari [halaman rilis](https://github.com/rayaamrullah/rehat/releases/latest).
2. Buka, lalu klik **Lihat contoh** untuk mencoba layarnya. Tekan Esc untuk keluar.
3. Atur jamnya, lalu klik **Aktifkan**.

Untuk berhenti, buka lagi di luar jam istirahat dan klik **Nonaktifkan**.

**Kalau macet:** tekan Ctrl+Alt+Del, lalu pilih Sign out atau matikan laptop. Rehat sengaja tidak menyentuh pintasan itu.

<br clear="both">

> [!WARNING]
> **Antivirus bisa menganggap Rehat berbahaya.** Windows Security pernah mengarantinanya sebagai trojan di laptop pembuatnya. Aplikasi ini belum bertanda tangan digital, menahan tombol seperti Alt+Tab selama layar blokir tampil, dan muncul lagi kalau dimatikan. Kami menduga pola itulah pemicunya, tapi belum ada konfirmasi dari Microsoft. Kalau ragu, baca kodenya dan build sendiri. Jangan matikan antivirusmu.

## Dibuat dengan vibe coding

Proyek ini **vibe coded**. Ide, aturan, dan keputusannya dari [Raya](https://github.com/rayaamrullah). Kodenya ditulis oleh Claude, AI buatan Anthropic, lewat obrolan.

Aturan waktunya punya unit test, dan alur utamanya sudah dicoba di emulator (Wine). Di Windows 11 asli, pemakaiannya baru sebentar. Anggap ini proyek pribadi, bukan produk yang sudah matang.

Rehat juga bukan pengaman yang mustahil ditembus. Tujuannya cuma membuat begadang sedikit lebih merepotkan.

## Untuk pengembang

<details>
<summary><b>Build sendiri</b></summary>

Butuh [Rust](https://rustup.rs) dan MinGW-w64 (untuk `gcc` dan `windres`).

```sh
rustup target add x86_64-pc-windows-gnu
cargo build --release --target x86_64-pc-windows-gnu
```

Menjalankan tes aturan waktu:

```sh
rustc --edition 2021 --test src/logika.rs -o uji
./uji
```

</details>

<details>
<summary><b>Isi kode</b></summary>

| Berkas | Isi |
|---|---|
| `src/logika.rs` | Aturan waktu, durasi, dan jatah |
| `src/tampilan.rs` | Teks dan tata letak tiap layar |
| `src/gambar.rs` | Warna, bentuk, dan bulan |
| `src/main.rs` | Jendela, tombol, dan penjaga |
| `src/data.rs` | Pengaturan dan riwayat |
| `src/sistem.rs` | Berkas, jadwal, dan proses Windows |
| `src/dasar.rs` | Pengganti pustaka standar Rust |

</details>

<details>
<summary><b>Perintah dan data</b></summary>

| Perintah | Fungsi |
|---|---|
| `Rehat.exe` | Pengaturan |
| `Rehat.exe /contoh` | Melihat layar blokir tanpa memblokir |
| `Rehat.exe /jaga` | Penjaga, dijalankan otomatis |

Data ada di `%LOCALAPPDATA%\Rehat`: `data.txt` untuk pengaturan dan `catatan.tsv` untuk riwayat alasan. Keduanya teks biasa.

</details>

## Lisensi

[MIT](LICENSE). Bebas dipakai, diubah, dan dibagikan, asalkan pemberitahuan lisensinya ikut disertakan.

<sub>Gambar layar blokir diambil di emulator, jadi font di Windows sedikit berbeda.</sub>
