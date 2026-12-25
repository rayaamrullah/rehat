//! Tata letak dan isi setiap layar, dalam satuan logis.
use crate::{gambar::*, logika::*, App, Layar, Mode};
use alloc::{format, string::{String, ToString}, vec::Vec};

pub const LEBAR: f64 = 1000.0;
pub const TINGGI: f64 = 700.0;
pub const ATUR_L: f64 = 520.0;
pub const ATUR_T: f64 = 458.0;
pub const PESAN_L: f64 = 372.0;
pub const PESAN_T: f64 = 84.0;
pub const KOTAK_HITUNG: Kotak = Kotak { x: 250.0, y: 206.0, l: 500.0, t: 168.0 };
pub const KOTAK_EDIT: Kotak = Kotak { x: 180.0, y: 232.0, l: 640.0, t: 104.0 };

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Aksi {
    Matikan, Simpan, KeAlasan,
    Kembali, Pilih(usize), Tunggu,
    Batal, Buka,
    Geser(bool, i64), Terapkan, Contoh, Nonaktif,
}
#[derive(Clone, Copy, PartialEq)]
pub enum Gaya { Utama, Biasa, Polos, Kartu, Kecil }

pub struct Tombol {
    pub k: Kotak,
    pub aksi: Aksi,
    pub label: String,
    pub sub: String,
    pub gaya: Gaya,
    pub aktif: bool,
}

pub fn jam(m: i64) -> String {
    format!("{:02}.{:02}", m / 60, m % 60)
}
fn lama(detik: i64) -> String {
    let m = (detik + 59) / 60;
    match (m / 60, m % 60) {
        (0, m) => format!("{m} menit"),
        (j, 0) => format!("{j} jam"),
        (j, m) => format!("{j} jam {m} menit"),
    }
}

pub fn tombol(p: &App) -> Vec<Tombol> {
    let mut v = Vec::new();
    let mut tambah = |x, y, l, t, aksi, label: &str, sub: &str, gaya, aktif| {
        v.push(Tombol { k: Kotak { x, y, l, t }, aksi, label: label.to_string(), sub: sub.to_string(), gaya, aktif })
    };
    match p.layar {
        Layar::Blokir => {
            let mati = if p.yakin_mati != 0 { "Klik lagi untuk mematikan" } else { "Matikan komputer" };
            tambah(145.0, 516.0, 250.0, 54.0, Aksi::Matikan, mati, "", Gaya::Utama, true);
            let sudah = p.mode == Mode::Jaga && p.data.malam_simpan == p.data.jadwal.malam(p.t);
            let simpan = if sudah { "Jatah simpan habis" } else { "Simpan dulu, 5 menit" };
            tambah(411.0, 516.0, 220.0, 54.0, Aksi::Simpan, simpan, "", Gaya::Biasa, !sudah);
            tambah(647.0, 516.0, 208.0, 54.0, Aksi::KeAlasan, "Buka blokir", "", Gaya::Biasa, true);
        }
        Layar::Alasan => {
            for (i, (buka, tunggu)) in PILIHAN.iter().enumerate() {
                let habis = i == 2 && p.riwayat.sejam_terpakai;
                let sub = if habis { "Jatah minggu ini habis".to_string() } else { format!("Tunggu {tunggu} menit dulu") };
                tambah(180.0 + i as f64 * 217.0, 398.0, 206.0, 84.0, Aksi::Pilih(i), &format!("{buka} menit"), &sub, Gaya::Kartu, !habis);
            }
            tambah(180.0, 522.0, 220.0, 54.0, Aksi::Tunggu, "Mulai menunggu", "", Gaya::Utama, alasan_cukup(&p.alasan));
            tambah(416.0, 522.0, 150.0, 54.0, Aksi::Kembali, "Tidak jadi", "", Gaya::Polos, true);
        }
        Layar::Tunggu => {
            if p.t >= p.siap_pada {
                tambah(274.0, 500.0, 220.0, 54.0, Aksi::Batal, "Tidak jadi", "", Gaya::Utama, true);
                tambah(510.0, 500.0, 216.0, 54.0, Aksi::Buka, &format!("Buka {} menit", PILIHAN[p.pilihan].0), "", Gaya::Biasa, true);
            } else {
                tambah(390.0, 500.0, 220.0, 54.0, Aksi::Batal, "Tidak jadi", "", Gaya::Utama, true);
            }
        }
        Layar::Atur => {
            for (i, sel) in [false, true].into_iter().enumerate() {
                let x = 40.0 + i as f64 * 228.0;
                tambah(x + 16.0, 202.0, 40.0, 40.0, Aksi::Geser(sel, -15), "\u{2212}", "", Gaya::Kecil, true);
                tambah(x + 156.0, 202.0, 40.0, 40.0, Aksi::Geser(sel, 15), "+", "", Gaya::Kecil, true);
            }
            let sama = p.data.aktif && p.rancangan == p.data.nanti.map_or(p.data.jadwal, |n| n.0);
            let label = if p.data.aktif { "Simpan" } else { "Aktifkan" };
            tambah(40.0, 370.0, 150.0, 48.0, Aksi::Terapkan, label, "", Gaya::Utama, p.rancangan.sah() && !sama);
            tambah(204.0, 370.0, 140.0, 48.0, Aksi::Contoh, "Lihat contoh", "", Gaya::Biasa, true);
            if p.data.aktif {
                tambah(352.0, 370.0, 128.0, 48.0, Aksi::Nonaktif, "Nonaktifkan", "", Gaya::Polos, true);
            }
        }
    }
    v
}

fn gambar_tombol(k: &Kanvas, p: &App) {
    for b in tombol(p) {
        let hover = p.hover == Some(b.aksi);
        let r = if b.gaya == Gaya::Kecil { b.k.t / 2.0 } else { 10.0 };
        let dipilih = b.aksi == Aksi::Pilih(p.pilihan);
        let mut warna = if b.aktif { TEKS } else { SAMAR };
        match b.gaya {
            Gaya::Utama if b.aktif => {
                k.bidang(b.k, r, if hover { 0xFFFFFF } else { BULAN });
                warna = LATAR;
            }
            Gaya::Utama => k.bidang(b.k, r, PERMUKAAN),
            Gaya::Biasa | Gaya::Kecil => {
                k.bidang(b.k, r, if hover { PERMUKAAN_TERANG } else { PERMUKAAN });
                k.bingkai(b.k, r, if b.aktif { GARIS } else { PERMUKAAN }, 1.0);
            }
            Gaya::Kartu => {
                k.bidang(b.k, r, if hover && !dipilih { PERMUKAAN_TERANG } else { PERMUKAAN });
                k.bingkai(b.k, r, if dipilih { BULAN } else if b.aktif { GARIS } else { PERMUKAAN }, if dipilih { 2.0 } else { 1.0 });
            }
            Gaya::Polos => warna = if hover { TEKS } else { REDUP },
        }
        if p.fokus == Some(b.aksi) {
            k.bingkai(Kotak { x: b.k.x - 4.0, y: b.k.y - 4.0, l: b.k.l + 8.0, t: b.k.t + 8.0 }, r + 4.0, REDUP, 1.5);
        }
        if b.gaya == Gaya::Kartu {
            k.teks(&b.label, b.k.x + 18.0, b.k.y + 11.0, b.k.l - 30.0, Huruf::Tebal, 19.0, warna, Rata::Kiri);
            k.teks(&b.sub, b.k.x + 18.0, b.k.y + 44.0, b.k.l - 24.0, Huruf::Biasa, 15.0, if b.aktif { REDUP } else { SAMAR }, Rata::Kiri);
        } else {
            let u = if b.gaya == Gaya::Kecil { 20.0 } else { 17.0 };
            k.teks(&b.label, b.k.x + 6.0, b.k.y + (b.k.t - u * 1.6) / 2.0 - 0.5, b.k.l - 12.0, Huruf::Tebal, u, warna, Rata::Tengah);
        }
    }
}

/// Lintasan bulan dari jam mulai ke jam selesai. Posisi bulan = sudah sejauh apa malam ini.
fn lintasan(k: &Kanvas, j: Jadwal, t: i64) {
    use libm::{asin, cos, sin};
    const DER: f64 = core::f64::consts::PI / 180.0;
    let (cx, atas, setengah, tinggi) = (500.0, 60.0, 390.0, 190.0);
    let r = (setengah * setengah + tinggi * tinggi) / (2.0 * tinggi);
    let cy = atas + r;
    let sudut = asin(setengah / r) / DER;
    let maju = j.kemajuan(t);
    let titik = |f: f64| {
        let x = (270.0 - sudut + 2.0 * sudut * f) * DER;
        (cx + r * cos(x), cy + r * sin(x))
    };
    k.busur(cx, cy, r, 270.0 - sudut, 2.0 * sudut, GARIS, 1.5);
    k.busur(cx, cy, r, 270.0 - sudut, 2.0 * sudut * maju, BULAN, 1.5);
    let mut m = 60 - j.mulai % 60;
    while m < j.panjang() {
        let f = m as f64 / j.panjang() as f64;
        let (x, y) = titik(f);
        k.lingkaran(x, y, 3.0, if f <= maju { BULAN } else { GARIS });
        m += 60;
    }
    for (f, isi) in [(0.0, j.mulai), (1.0, j.selesai)] {
        let (x, y) = titik(f);
        k.lingkaran(x, y, 4.0, if f <= maju { BULAN } else { GARIS });
        k.teks(&jam(isi), x - 50.0, y + 32.0, 100.0, Huruf::Biasa, 16.0, REDUP, Rata::Tengah);
    }
    let (x, y) = titik(maju);
    k.bulan(x, y, 25.0, fase_bulan(t));
}

pub fn gambar_layar(k: &Kanvas, p: &App) {
    // Contoh dibuka siang hari: anggap saja sudah 1 jam 40 menit berjalan.
    let j = p.data.jadwal;
    let j = if p.mode == Mode::Contoh { p.data.nanti.map_or(j, |n| n.0) } else { j };
    let t = if p.mode == Mode::Contoh && !j.memblokir(p.t) { p.t + j.ke_mulai(p.t) + 6000 } else { p.t };
    match p.layar {
        Layar::Blokir => {
            lintasan(k, j, t);
            let m = t.rem_euclid(HARI) / 60;
            k.teks(&jam(m), 0.0, 192.0, LEBAR, Huruf::Judul, 92.0, TEKS, Rata::Tengah);
            let judul = if m < 720 { "Sudah lewat tengah malam" } else { "Waktunya laptop istirahat" };
            k.teks(judul, 0.0, 366.0, LEBAR, Huruf::Judul, 36.0, TEKS, Rata::Tengah);
            let sub = format!("Terbuka lagi jam {}, {} lagi.", jam(j.selesai), lama(j.ke_selesai(t)));
            k.teks(&sub, 0.0, 430.0, LEBAR, Huruf::Biasa, 18.0, REDUP, Rata::Tengah);
        }
        Layar::Alasan => {
            k.teks("Kenapa harus dibuka?", 180.0, 96.0, 640.0, Huruf::Judul, 36.0, TEKS, Rata::Kiri);
            let r = &p.riwayat;
            let sub = match &r.terakhir {
                None => "Belum pernah ada alasan sebelumnya. Ini yang pertama.".to_string(),
                Some(_) if r.kali == 0 => "Kamu belum buka blokir dalam 7 hari terakhir.".to_string(),
                Some(_) => format!("Dalam 7 hari terakhir kamu sudah buka blokir {} kali.", r.kali),
            };
            k.teks(&sub, 180.0, 154.0, 640.0, Huruf::Biasa, 17.0, REDUP, Rata::Kiri);
            if let Some(x) = &r.terakhir {
                k.teks(&format!("Alasan terakhirmu: \u{201C}{x}\u{201D}"), 180.0, 182.0, 640.0, Huruf::Biasa, 17.0, REDUP, Rata::Kiri);
            }
            k.bidang(KOTAK_EDIT, 10.0, PERMUKAAN);
            k.bingkai(KOTAK_EDIT, 10.0, GARIS, 1.0);
            let ket = if alasan_cukup(&p.alasan) { "Buka berapa lama?" } else { "Tulis alasannya, minimal 3 kata dan 15 huruf." };
            k.teks(ket, 180.0, 356.0, 640.0, Huruf::Biasa, 16.0, REDUP, Rata::Kiri);
        }
        Layar::Tunggu => {
            let sisa = (p.siap_pada - p.t).max(0);
            let siap = sisa == 0;
            let judul = if siap { "Masih perlu dibuka?" } else { "Tunggu sebentar" };
            k.teks(judul, 0.0, 130.0, LEBAR, Huruf::Judul, 36.0, TEKS, Rata::Tengah);
            k.teks(&format!("{:02}.{:02}", sisa / 60, sisa % 60), 0.0, 206.0, LEBAR, Huruf::Judul, 104.0, if siap { SAMAR } else { BULAN }, Rata::Tengah);
            k.teks("Alasan yang kamu tulis:", 0.0, 390.0, LEBAR, Huruf::Biasa, 16.0, REDUP, Rata::Tengah);
            k.teks(&format!("\u{201C}{}\u{201D}", p.alasan), 100.0, 420.0, 800.0, Huruf::Biasa, 19.0, TEKS, Rata::Tengah);
        }
        Layar::Atur => {
            k.bulan(62.0, 62.0, 18.0, fase_bulan(p.t));
            k.teks("Rehat", 98.0, 38.0, 300.0, Huruf::Judul, 30.0, TEKS, Rata::Kiri);
            let d = &p.data;
            let status = if !d.aktif {
                "Belum aktif. Pilih jam istirahat laptopmu.".to_string()
            } else {
                format!("Aktif. Malam ini mulai jam {}.", jam(d.jadwal.mulai))
            };
            k.teks(&status, 40.0, 100.0, 440.0, Huruf::Biasa, 17.0, REDUP, Rata::Kiri);
            for (i, (nama, v)) in [("Mulai", p.rancangan.mulai), ("Selesai", p.rancangan.selesai)].into_iter().enumerate() {
                let x = 40.0 + i as f64 * 228.0;
                let kot = Kotak { x, y: 150.0, l: 212.0, t: 112.0 };
                k.bidang(kot, 12.0, PERMUKAAN);
                k.teks(nama, x + 18.0, 160.0, 150.0, Huruf::Biasa, 15.0, REDUP, Rata::Kiri);
                k.teks(&jam(v), x + 56.0, 198.0, 100.0, Huruf::Judul, 30.0, TEKS, Rata::Tengah);
            }
            let ket = if !p.rancangan.sah() {
                "Lama istirahat harus antara 1 dan 12 jam.".to_string()
            } else {
                format!("Laptop istirahat {}.", lama(p.rancangan.panjang() * 60))
            };
            k.teks(&ket, 40.0, 280.0, 440.0, Huruf::Biasa, 16.0, TEKS, Rata::Kiri);
            let kabar = match (&p.kabar, d.nanti) {
                (x, _) if !x.is_empty() => x.clone(),
                (_, Some((n, _))) => format!("Mulai besok: {} sampai {}.", jam(n.mulai), jam(n.selesai)),
                _ => "Jam yang lebih longgar baru berlaku besok.".to_string(),
            };
            k.teks(&kabar, 40.0, 308.0, 440.0, Huruf::Biasa, 16.0, REDUP, Rata::Kiri);
        }
    }
    gambar_tombol(k, p);
    if p.mode == Mode::Contoh {
        k.teks("Ini hanya contoh. Tekan Esc untuk keluar.", 0.0, 640.0, LEBAR, Huruf::Biasa, 15.0, SAMAR, Rata::Tengah);
    }
}

pub fn gambar_pesan(k: &Kanvas, judul: &str, isi: &str, fase: f64) {
    k.bidang(Kotak { x: -20.0, y: -20.0, l: PESAN_L + 40.0, t: PESAN_T + 40.0 }, 1.0, LATAR);
    k.bulan(42.0, 42.0, 15.0, fase);
    k.teks(judul, 76.0, 14.0, PESAN_L - 88.0, Huruf::Tebal, 16.0, TEKS, Rata::Kiri);
    k.teks(isi, 76.0, 41.0, PESAN_L - 88.0, Huruf::Biasa, 15.0, REDUP, Rata::Kiri);
}
