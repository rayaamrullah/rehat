//! Aturan waktu, tanpa ketergantungan pada Windows supaya mudah diuji.
//! Semua waktu adalah detik lokal sejak 1970 (i64).

pub const HARI: i64 = 86_400;
pub const JEDA_PERINGATAN: i64 = 10 * 60;
pub const SIMPAN: i64 = 5 * 60;
/// (menit terbuka, menit menunggu)
pub const PILIHAN: [(i64, i64); 3] = [(15, 2), (30, 5), (60, 15)];

/// Jam blokir, dalam menit sejak tengah malam.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Jadwal {
    pub mulai: i64,
    pub selesai: i64,
}

impl Jadwal {
    pub fn panjang(self) -> i64 {
        (self.selesai - self.mulai).rem_euclid(1440)
    }
    /// 1 sampai 12 jam, supaya laptop tidak mungkin terkunci seharian.
    pub fn sah(self) -> bool {
        (60..=720).contains(&self.panjang())
    }
    /// Detik yang sudah lewat sejak jam mulai terakhir.
    fn sejak_mulai(self, t: i64) -> i64 {
        (t - self.mulai * 60).rem_euclid(HARI)
    }
    pub fn memblokir(self, t: i64) -> bool {
        self.sejak_mulai(t) < self.panjang() * 60
    }
    pub fn ke_mulai(self, t: i64) -> i64 {
        (self.mulai * 60 - t).rem_euclid(HARI)
    }
    pub fn ke_selesai(self, t: i64) -> i64 {
        let d = (self.selesai * 60 - t).rem_euclid(HARI);
        if d == 0 { HARI } else { d }
    }
    /// 0.0 di awal malam, 1.0 di akhir.
    pub fn kemajuan(self, t: i64) -> f64 {
        let p = self.sejak_mulai(t) as f64 / (self.panjang() * 60) as f64;
        if p > 1.0 { 1.0 } else { p }
    }
    /// Nomor malam: tetap sama walau sudah lewat tengah malam.
    pub fn malam(self, t: i64) -> i64 {
        (t - self.mulai * 60).div_euclid(HARI)
    }
    /// Benar kalau jadwal baru menutupi seluruh jadwal lama.
    pub fn lebih_ketat_dari(self, lama: Jadwal) -> bool {
        let geser = (lama.mulai - self.mulai).rem_euclid(1440);
        geser + lama.panjang() <= self.panjang()
    }
}

/// Izin yang masih berlaku. Izin yang terlalu jauh di depan dianggap tidak sah (jam dimundurkan).
pub fn izin_berlaku(sampai: i64, t: i64) -> bool {
    sampai > t && sampai - t <= 3600
}

pub fn alasan_cukup(s: &str) -> bool {
    s.trim().chars().count() >= 15 && s.split_whitespace().count() >= 3
}

/// (tahun, bulan, tanggal) dari nomor hari sejak 1970.
pub fn tanggal(hari: i64) -> (i64, i64, i64) {
    let z = hari + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + (m <= 2) as i64, m, doy - (153 * mp + 2) / 5 + 1)
}

/// Fase bulan rata-rata: 0 bulan baru, 0.5 purnama.
pub fn fase_bulan(t: i64) -> f64 {
    let hari = (t - 947_182_440) as f64 / HARI as f64; // bulan baru 6 Jan 2000 18:14
    let f = hari / 29.530_588_853;
    let k = f as i64 as f64;
    f - k
}

#[cfg(test)]
mod uji {
    use super::*;
    const J: Jadwal = Jadwal { mulai: 21 * 60, selesai: 4 * 60 };
    fn p(h: i64, j: i64, m: i64) -> i64 { h * HARI + j * 3600 + m * 60 }

    #[test]
    fn blokir_lewat_tengah_malam() {
        assert!(!J.memblokir(p(10, 20, 59)));
        assert!(J.memblokir(p(10, 21, 0)));
        assert!(J.memblokir(p(11, 0, 0)));
        assert!(J.memblokir(p(11, 3, 59)));
        assert!(!J.memblokir(p(11, 4, 0)));
        assert!(!J.memblokir(p(11, 12, 0)));
    }
    #[test]
    fn blokir_dalam_satu_hari() {
        let j = Jadwal { mulai: 13 * 60, selesai: 15 * 60 };
        assert!(j.memblokir(p(1, 14, 0)) && !j.memblokir(p(1, 15, 0)) && !j.memblokir(p(1, 12, 59)));
    }
    #[test]
    fn malam_tetap_sama() {
        assert_eq!(J.malam(p(10, 21, 0)), J.malam(p(11, 3, 0)));
        assert_ne!(J.malam(p(10, 21, 0)), J.malam(p(11, 21, 0)));
    }
    #[test]
    fn ketat_dan_longgar() {
        let j = |a: i64, b: i64| Jadwal { mulai: a * 60, selesai: b * 60 };
        assert!(j(20, 4).lebih_ketat_dari(J));
        assert!(j(21, 5).lebih_ketat_dari(J));
        assert!(J.lebih_ketat_dari(J));
        assert!(!j(22, 4).lebih_ketat_dari(J));
        assert!(!j(21, 3).lebih_ketat_dari(J));
        assert!(!j(20, 3).lebih_ketat_dari(J));
        assert!(!j(9, 12).lebih_ketat_dari(J));
    }
    #[test]
    fn batas_panjang() {
        assert!(J.sah());
        assert!(!Jadwal { mulai: 60, selesai: 60 }.sah());
        assert!(!Jadwal { mulai: 8 * 60, selesai: 21 * 60 }.sah());
    }
    #[test]
    fn izin() {
        assert!(izin_berlaku(1000, 999) && !izin_berlaku(1000, 1000) && !izin_berlaku(10_000, 1000));
    }
    #[test]
    fn hitungan() {
        assert_eq!(J.ke_selesai(p(1, 22, 0)), 6 * 3600);
        assert_eq!(J.ke_mulai(p(1, 20, 50)), 600);
        assert_eq!(tanggal(20_812), (2026, 12, 25));
        assert_eq!(tanggal(11_016), (2000, 2, 29));
        assert!((J.kemajuan(p(2, 0, 30)) - 0.5).abs() < 1e-9);
    }
    #[test]
    fn purnama() {
        // purnama 24 Des 2026 01:28 UTC
        let f = fase_bulan(20_811 * HARI + 5280);
        assert!((f - 0.5).abs() < 0.03, "{f}");
    }
    #[test]
    fn alasan() {
        assert!(!alasan_cukup("bentar doang"));
        assert!(!alasan_cukup("aaaaaaaaaaaaaaaaaaaaaa"));
        assert!(alasan_cukup("kirim tugas fiqh malam ini"));
    }
}
