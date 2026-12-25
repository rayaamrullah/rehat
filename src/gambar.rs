//! Menggambar dengan GDI (teks) dan GDI+ (bentuk halus). Penyangga dibuat hanya
//! sebesar area yang berubah lalu dibuang, supaya memori tetap kecil.
use crate::sistem::w;
use alloc::vec::Vec;
use core::ptr::null_mut;
use windows_sys::Win32::{Foundation::*, Graphics::{Gdi::*, GdiPlus::*}};

pub const LATAR: u32 = 0x121726;
pub const PERMUKAAN: u32 = 0x1D2439;
pub const PERMUKAAN_TERANG: u32 = 0x28314C;
pub const GARIS: u32 = 0x3A4464;
pub const TEKS: u32 = 0xF0EADB;
pub const REDUP: u32 = 0xA3ABC4;
pub const SAMAR: u32 = 0x7E88A8;
pub const BULAN: u32 = 0xEFE6CC;

pub fn bgr(c: u32) -> u32 {
    (c & 0xFF) << 16 | c & 0xFF00 | c >> 16
}
fn argb(c: u32) -> u32 {
    0xFF00_0000 | c
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Kotak { pub x: f64, pub y: f64, pub l: f64, pub t: f64 }
impl Kotak {
    pub fn memuat(self, x: f64, y: f64) -> bool {
        x >= self.x && y >= self.y && x < self.x + self.l && y < self.y + self.t
    }
}

#[derive(Clone, Copy)]
pub enum Huruf { Judul, Biasa, Tebal }
#[derive(Clone, Copy, PartialEq)]
pub enum Rata { Kiri, Tengah }

pub fn font(h: Huruf, px: f64) -> HFONT {
    let (nama, tebal) = match h {
        Huruf::Judul => ("Georgia", 400),
        Huruf::Biasa => ("Segoe UI", 400),
        Huruf::Tebal => ("Segoe UI Semibold", 600),
    };
    unsafe { CreateFontW(-(px + 0.5) as i32, 0, 0, 0, tebal, 0, 0, 0, DEFAULT_CHARSET as u32, 0, 0, CLEARTYPE_QUALITY as u32, 0, w(nama).as_ptr()) }
}

/// Kanvas dalam satuan logis: dikali `s`, digeser `gx, gy`.
pub struct Kanvas { dc: HDC, g: *mut GpGraphics, ox: f64, oy: f64, s: f64 }

impl Kanvas {
    fn x(&self, v: f64) -> f32 { (v * self.s + self.ox) as f32 }
    fn y(&self, v: f64) -> f32 { (v * self.s + self.oy) as f32 }
    fn p(&self, v: f64) -> f32 { (v * self.s) as f32 }

    pub fn teks(&self, isi: &str, x: f64, y: f64, lebar: f64, h: Huruf, ukuran: f64, warna: u32, rata: Rata) {
        unsafe {
            let f = font(h, ukuran * self.s);
            let lama = SelectObject(self.dc, f);
            SetTextColor(self.dc, bgr(warna));
            let mut b = w(isi);
            let mut r = RECT { left: self.x(x) as i32, top: self.y(y) as i32, right: self.x(x + lebar) as i32, bottom: self.y(y + ukuran * 1.6) as i32 };
            let a = if rata == Rata::Tengah { DT_CENTER } else { DT_LEFT };
            DrawTextW(self.dc, b.as_mut_ptr(), -1, &mut r, a | DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX | DT_END_ELLIPSIS);
            SelectObject(self.dc, lama);
            DeleteObject(f);
        }
    }

    fn jalur_bulat(&self, k: Kotak, r: f64) -> *mut GpPath {
        unsafe {
            let mut p = null_mut();
            GdipCreatePath(0, &mut p);
            let (x, y, l, t, d) = (self.x(k.x), self.y(k.y), self.p(k.l), self.p(k.t), self.p(r * 2.0));
            GdipAddPathArc(p, x, y, d, d, 180.0, 90.0);
            GdipAddPathArc(p, x + l - d, y, d, d, 270.0, 90.0);
            GdipAddPathArc(p, x + l - d, y + t - d, d, d, 0.0, 90.0);
            GdipAddPathArc(p, x, y + t - d, d, d, 90.0, 90.0);
            GdipClosePathFigure(p);
            p
        }
    }
    pub fn bidang(&self, k: Kotak, r: f64, warna: u32) {
        unsafe {
            let p = self.jalur_bulat(k, r);
            let mut b = null_mut();
            GdipCreateSolidFill(argb(warna), &mut b);
            GdipFillPath(self.g, b as _, p);
            GdipDeleteBrush(b as _);
            GdipDeletePath(p);
        }
    }
    pub fn bingkai(&self, k: Kotak, r: f64, warna: u32, tebal: f64) {
        unsafe {
            let p = self.jalur_bulat(k, r);
            let pen = self.pena(warna, tebal);
            GdipDrawPath(self.g, pen, p);
            GdipDeletePen(pen);
            GdipDeletePath(p);
        }
    }
    fn pena(&self, warna: u32, tebal: f64) -> *mut GpPen {
        let mut pen = null_mut();
        unsafe {
            GdipCreatePen1(argb(warna), self.p(tebal).max(1.0), UnitPixel, &mut pen);
            GdipSetPenStartCap(pen, LineCapRound);
            GdipSetPenEndCap(pen, LineCapRound);
        }
        pen
    }
    pub fn busur(&self, cx: f64, cy: f64, r: f64, dari: f64, sapuan: f64, warna: u32, tebal: f64) {
        unsafe {
            let pen = self.pena(warna, tebal);
            GdipDrawArc(self.g, pen, self.x(cx - r), self.y(cy - r), self.p(2.0 * r), self.p(2.0 * r), dari as f32, sapuan as f32);
            GdipDeletePen(pen);
        }
    }
    pub fn lingkaran(&self, cx: f64, cy: f64, r: f64, warna: u32) {
        unsafe {
            let mut b = null_mut();
            GdipCreateSolidFill(argb(warna), &mut b);
            GdipFillEllipse(self.g, b as _, self.x(cx - r), self.y(cy - r), self.p(2.0 * r), self.p(2.0 * r));
            GdipDeleteBrush(b as _);
        }
    }
    /// Bulan dengan fase sebenarnya (0 baru, 0.5 purnama).
    pub fn bulan(&self, cx: f64, cy: f64, r: f64, fase: f64) {
        use libm::{cos, sin};
        const PI: f64 = core::f64::consts::PI;
        self.lingkaran(cx, cy, r + 9.0, LATAR); // memberi jarak dari garis lintasan
        self.lingkaran(cx, cy, r, PERMUKAAN_TERANG);
        let sisi = if fase < 0.5 { 1.0 } else { -1.0 };
        let c = cos(2.0 * PI * fase);
        let mut t: Vec<PointF> = Vec::new();
        for i in 0..=48 {
            let a = -PI / 2.0 + PI * i as f64 / 48.0;
            t.push(PointF { X: self.x(cx + sisi * r * cos(a)), Y: self.y(cy + r * sin(a)) });
        }
        for i in 0..=48 {
            let a = PI / 2.0 - PI * i as f64 / 48.0;
            t.push(PointF { X: self.x(cx + sisi * r * c * cos(a)), Y: self.y(cy + r * sin(a)) });
        }
        unsafe {
            let mut b = null_mut();
            GdipCreateSolidFill(argb(BULAN), &mut b);
            GdipFillPolygon(self.g, b as _, t.as_ptr(), t.len() as i32, FillModeAlternate);
            // bercak halus, hanya di bagian yang terang
            let mut p = null_mut();
            GdipCreatePath(0, &mut p);
            GdipAddPathPolygon(p, t.as_ptr(), t.len() as i32);
            GdipSetClipPath(self.g, p, CombineModeReplace);
            for (dx, dy, k) in [(-0.34, -0.30, 0.27), (0.22, -0.42, 0.15), (0.30, 0.12, 0.21), (-0.22, 0.36, 0.17)] {
                self.lingkaran(cx + dx * r, cy + dy * r, k * r, 0xDDD2B2);
            }
            GdipResetClip(self.g);
            GdipDeletePath(p);
            GdipDeleteBrush(b as _);
        }
    }
}

pub fn mulai_gdiplus() {
    unsafe {
        let mut token = 0usize;
        let mut masuk: GdiplusStartupInput = core::mem::zeroed();
        masuk.GdiplusVersion = 1;
        GdiplusStartup(&mut token, &masuk, null_mut());
    }
}

/// Dipanggil saat WM_PAINT.
pub fn lukis(hwnd: HWND, s: f64, gx: f64, gy: f64, isi: impl FnOnce(&Kanvas)) {
    unsafe {
        let mut ps: PAINTSTRUCT = core::mem::zeroed();
        let dc = BeginPaint(hwnd, &mut ps);
        let r = ps.rcPaint;
        let (l, t) = (r.right - r.left, r.bottom - r.top);
        if l > 0 && t > 0 {
            let mem = CreateCompatibleDC(dc);
            let bmp = CreateCompatibleBitmap(dc, l, t);
            let lama = SelectObject(mem, bmp);
            let kuas = CreateSolidBrush(bgr(LATAR));
            FillRect(mem, &RECT { left: 0, top: 0, right: l, bottom: t }, kuas);
            DeleteObject(kuas);
            SetBkMode(mem, TRANSPARENT as _);
            let mut g = null_mut();
            GdipCreateFromHDC(mem, &mut g);
            GdipSetSmoothingMode(g, SmoothingModeAntiAlias);
            GdipSetPixelOffsetMode(g, PixelOffsetModeHalf);
            isi(&Kanvas { dc: mem, g, ox: gx - r.left as f64, oy: gy - r.top as f64, s });
            GdipFlush(g, FlushIntentionSync);
            GdipDeleteGraphics(g);
            BitBlt(dc, r.left, r.top, l, t, mem, 0, 0, SRCCOPY);
            SelectObject(mem, lama);
            DeleteObject(bmp);
            DeleteDC(mem);
        }
        EndPaint(hwnd, &ps);
    }
}
