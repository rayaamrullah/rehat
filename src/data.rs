//! Pengaturan dan catatan, disimpan sebagai teks biasa di %LOCALAPPDATA%\Rehat.
use crate::{logika::*, sistem::*};
use alloc::{format, string::{String, ToString}, vec::Vec};

#[derive(Clone)]
pub struct Data {
    pub aktif: bool,
    pub jadwal: Jadwal,
    /// Jadwal yang lebih longgar, dan kapan mulai berlaku.
    pub nanti: Option<(Jadwal, i64)>,
    pub izin: i64,
    pub malam_simpan: i64,
}

pub struct Riwayat {
    pub kali: usize,
    pub terakhir: Option<String>,
    pub sejam_terpakai: bool,
}

fn jalur(n: &str) -> String {
    format!("{}\\{n}", map_rehat())
}

impl Data {
    pub fn muat() -> Data {
        let teks = String::from_utf8_lossy(&baca(&jalur("data.txt")).unwrap_or_default()).to_string();
        let ambil = |k: &str| teks.lines().find_map(|b| {
            let (a, v) = b.split_once('=')?;
            if a.trim() == k { v.trim().parse::<i64>().ok() } else { None }
        });
        let jad = |a: &str, b: &str| {
            let j = Jadwal { mulai: ambil(a)?.rem_euclid(1440), selesai: ambil(b)?.rem_euclid(1440) };
            if j.sah() { Some(j) } else { None }
        };
        Data {
            aktif: ambil("aktif") == Some(1),
            jadwal: jad("mulai", "selesai").unwrap_or(Jadwal { mulai: 21 * 60, selesai: 4 * 60 }),
            nanti: jad("nanti_mulai", "nanti_selesai").and_then(|j| Some((j, ambil("nanti_sejak")?))),
            izin: ambil("izin").unwrap_or(0),
            malam_simpan: ambil("malam_simpan").unwrap_or(-1),
        }
    }
    pub fn simpan(&self) -> bool {
        let mut s = format!(
            "aktif={}\r\nmulai={}\r\nselesai={}\r\nizin={}\r\nmalam_simpan={}\r\n",
            self.aktif as i32, self.jadwal.mulai, self.jadwal.selesai, self.izin, self.malam_simpan
        );
        if let Some((j, t)) = self.nanti {
            s += &format!("nanti_mulai={}\r\nnanti_selesai={}\r\nnanti_sejak={t}\r\n", j.mulai, j.selesai);
        }
        tulis(&jalur("data.txt"), s.as_bytes())
    }
    /// Memakai jadwal longgar kalau waktunya sudah tiba.
    pub fn terapkan_nanti(&mut self, t: i64) -> bool {
        match self.nanti {
            Some((j, sejak)) if t >= sejak => {
                self.jadwal = j;
                self.nanti = None;
                true
            }
            _ => false,
        }
    }
    /// Mengetatkan berlaku langsung, melonggarkan baru setelah malam ini selesai.
    pub fn ubah(&mut self, baru: Jadwal, t: i64) {
        if !self.aktif || baru.lebih_ketat_dari(self.jadwal) {
            self.jadwal = baru;
            self.nanti = None;
        } else {
            self.nanti = Some((baru, t + self.jadwal.ke_selesai(t)));
        }
    }
}

pub fn catat(t: i64, jenis: &str, menit: i64, alasan: &str) {
    let (y, b, h) = tanggal(t.div_euclid(HARI));
    let m = t.rem_euclid(HARI) / 60;
    let bersih: String = alasan.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
    let bersih = bersih.split_whitespace().collect::<Vec<_>>().join(" ");
    tambahkan(&jalur("catatan.tsv"), &format!("{t}\t{y}-{b:02}-{h:02} {:02}:{:02}\t{jenis}\t{menit}\t{bersih}\r\n", m / 60, m % 60));
}

pub fn riwayat(t: i64) -> Riwayat {
    let teks = String::from_utf8_lossy(&baca(&jalur("catatan.tsv")).unwrap_or_default()).to_string();
    let mut r = Riwayat { kali: 0, terakhir: None, sejam_terpakai: false };
    for baris in teks.lines() {
        let k: Vec<&str> = baris.split('\t').collect();
        if k.len() < 5 || k[2] != "buka" {
            continue;
        }
        r.terakhir = Some(k[4].to_string());
        if k[0].parse::<i64>().map_or(false, |x| t - x < 7 * HARI) {
            r.kali += 1;
            r.sejam_terpakai |= k[3] == "60";
        }
    }
    r
}
