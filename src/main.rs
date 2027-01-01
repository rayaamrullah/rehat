//! Rehat: laptop istirahat di malam hari.
//!   Rehat.exe          pengaturan
//!   Rehat.exe /jaga    penjaga, dijalankan Task Scheduler
//!   Rehat.exe /contoh  melihat layar blokir tanpa benar-benar memblokir
#![no_std]
#![no_main]
#![allow(static_mut_refs)]
extern crate alloc;

mod data;
mod dasar;
mod gambar;
mod logika;
mod sistem;
mod tampilan;

use alloc::{format, string::{String, ToString}, vec, vec::Vec};
use core::ptr::{null, null_mut};
use data::*;
use gambar::*;
use logika::*;
use sistem::*;
use tampilan::*;
use windows_sys::Win32::{
    Foundation::*, Graphics::{Dwm::*, Gdi::*}, System::{LibraryLoader::GetModuleHandleW, Threading::*},
    UI::{Controls::EM_LIMITTEXT, HiDpi::*, Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};

#[derive(Clone, Copy, PartialEq)]
pub enum Mode { Atur, Jaga, Contoh }
#[derive(Clone, Copy, PartialEq)]
pub enum Layar { Blokir, Alasan, Tunggu, Atur }

pub struct App {
    pub mode: Mode,
    pub layar: Layar,
    pub data: Data,
    pub riwayat: Riwayat,
    pub t: i64,
    pub hover: Option<Aksi>,
    pub fokus: Option<Aksi>,
    pub pilihan: usize,
    pub alasan: String,
    pub siap_pada: i64,
    pub yakin_mati: i64,
    pub rancangan: Jadwal,
    pub kabar: String,
    s: f64, gx: f64, gy: f64,
    jaga: HWND, hwnd: HWND, edit: HWND, pesan: HWND,
    latar: Vec<HWND>,
    font_edit: HFONT, kuas_edit: HBRUSH, edit_asli: isize,
    tampil: bool,
    pesan_teks: (String, String), pesan_sampai: i64, pesan_s: f64,
    peringatan: i32,
    mulai_contoh: i64,
}
static mut APP: Option<App> = None;
fn a() -> &'static mut App {
    unsafe { APP.as_mut().unwrap() }
}
fn inst() -> HINSTANCE {
    unsafe { GetModuleHandleW(null()) }
}

#[no_mangle]
pub extern "system" fn WinMain(_: HINSTANCE, _: HINSTANCE, _: *const u8, _: i32) -> i32 {
    let baris = unsafe { dasar::baris_perintah() };
    let ada = |x: &str| baris.contains(x);
    unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    mulai_gdiplus();

    let data = Data::muat();
    let mode = if ada("/jaga") { Mode::Jaga } else if ada("/contoh") { Mode::Contoh } else { Mode::Atur };
    let t = sekarang();
    if mode == Mode::Atur && data.aktif && data.jadwal.memblokir(t) {
        kotak_pesan(&format!("Pengaturan bisa dibuka lagi setelah jam {}.", jam(data.jadwal.selesai)));
        jalankan(&format!("\"{}\" /jaga", exe_terpasang()), false);
        return 0;
    }
    if mode == Mode::Jaga {
        unsafe {
            CreateMutexW(null(), 0, w("Local\\RehatJaga").as_ptr());
            if GetLastError() == ERROR_ALREADY_EXISTS {
                return 0;
            }
        }
    }
    let rancangan = data.nanti.map_or(data.jadwal, |n| n.0);
    unsafe {
        APP = Some(App {
            mode, layar: if mode == Mode::Atur { Layar::Atur } else { Layar::Blokir }, data, riwayat: riwayat(t), t,
            hover: None, fokus: None, pilihan: 0, alasan: String::new(), siap_pada: 0, yakin_mati: 0, rancangan, kabar: String::new(),
            s: 1.0, gx: 0.0, gy: 0.0, jaga: null_mut(), hwnd: null_mut(), edit: null_mut(), pesan: null_mut(), latar: Vec::new(),
            font_edit: null_mut(), kuas_edit: CreateSolidBrush(bgr(PERMUKAAN)), edit_asli: 0, tampil: false,
            pesan_teks: (String::new(), String::new()), pesan_sampai: 0, pesan_s: 1.0, peringatan: 0, mulai_contoh: t,
        });
        for (nama, f) in [("RehatUtama", proc_utama as WNDPROC_), ("RehatLatar", proc_latar), ("RehatPesan", proc_pesan), ("RehatJaga", proc_jaga)] {
            let n = w(nama);
            let mut k: WNDCLASSW = core::mem::zeroed();
            k.lpfnWndProc = Some(f);
            k.hInstance = inst();
            k.lpszClassName = n.as_ptr();
            k.hCursor = LoadCursorW(null_mut(), IDC_ARROW);
            k.hIcon = LoadIconW(inst(), 1 as _);
            k.hbrBackground = CreateSolidBrush(bgr(LATAR));
            RegisterClassW(&k);
        }
        let n = w("RehatJaga");
        a().jaga = CreateWindowExW(0, n.as_ptr(), n.as_ptr(), 0, 0, 0, 0, 0, null_mut(), null_mut(), inst(), null());
        match mode {
            Mode::Atur => jendela_atur(),
            Mode::Contoh => tampilkan(),
            Mode::Jaga => {
                SetWindowsHookExW(WH_KEYBOARD_LL, Some(kait), inst(), 0);
            }
        }
        detak();
        SetTimer(a().jaga, 1, 1000, None);
        let mut m: MSG = core::mem::zeroed();
        while GetMessageW(&mut m, null_mut(), 0, 0) > 0 {
            TranslateMessage(&m);
            DispatchMessageW(&m);
        }
    }
    0
}
#[allow(non_camel_case_types)]
type WNDPROC_ = unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT;

fn kotak_pesan(s: &str) {
    unsafe { MessageBoxW(null_mut(), w(s).as_ptr(), w("Rehat").as_ptr(), MB_OK | MB_ICONINFORMATION | MB_SETFOREGROUND) };
}

// ---------- Penjaga ----------

/// Dipanggil sekali per detik.
fn detak() {
    let p = a();
    let menit_lama = p.t / 60;
    p.t = sekarang();
    let t = p.t;
    if p.yakin_mati != 0 && t >= p.yakin_mati {
        p.yakin_mati = 0;
        segarkan();
    }
    if p.pesan_sampai != 0 && t >= p.pesan_sampai {
        p.pesan_sampai = 0;
        unsafe { ShowWindow(p.pesan, SW_HIDE) };
    }
    match p.mode {
        Mode::Atur => {
            if p.data.terapkan_nanti(t) {
                p.data.simpan();
                segarkan();
            }
            return;
        }
        Mode::Contoh => {
            if t - p.mulai_contoh > 180 {
                return keluar();
            }
        }
        Mode::Jaga => {
            if p.data.terapkan_nanti(t) {
                p.data.simpan();
                pasang_jadwal(p.data.jadwal.mulai, p.data.jadwal.panjang());
            }
            let j = p.data.jadwal;
            if !p.data.aktif {
                return keluar();
            }
            if !j.memblokir(t) {
                sembunyikan();
                let sisa = j.ke_mulai(t);
                if sisa > JEDA_PERINGATAN + 5 {
                    // Jangan keluar kalau pesan penutup masih terlihat.
                    if p.pesan_sampai == 0 { keluar(); }
                    return;
                }
                let tahap = if sisa <= 60 { 2 } else { 1 };
                if p.peringatan < tahap {
                    p.peringatan = tahap;
                    let menit = (sisa + 59) / 60;
                    pesan(&format!("{menit} menit lagi laptop istirahat"), "Selesaikan dan simpan dulu kerjaanmu.");
                }
                return;
            }
            if izin_berlaku(p.data.izin, t) {
                sembunyikan();
                if p.data.izin - t <= 60 && p.peringatan != 3 {
                    p.peringatan = 3;
                    pesan("1 menit lagi laptop istirahat", "Simpan dulu kerjaanmu.");
                }
                return;
            }
            if !p.tampil {
                p.peringatan = 0;
                tampilkan();
            }
            ke_depan();
        }
    }
    if p.layar == Layar::Tunggu {
        // Sudah boleh dibuka tapi dibiarkan 10 menit: anggap batal.
        if t > p.siap_pada + 600 {
            ganti_layar(Layar::Blokir);
        } else if t < p.siap_pada {
            segarkan_kotak(KOTAK_HITUNG);
        } else if t <= p.siap_pada + 1 {
            segarkan();
        }
    }
    if t / 60 != menit_lama {
        segarkan();
    }
}

fn keluar() {
    unsafe { PostQuitMessage(0) };
}

/// Menahan pintasan yang bisa memindahkan jendela. Ctrl+Alt+Del sengaja tidak tersentuh.
unsafe extern "system" fn kait(kode: i32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if kode == HC_ACTION as i32 && a().tampil {
        let k = &*(lp as *const KBDLLHOOKSTRUCT);
        let alt = k.flags & LLKHF_ALTDOWN != 0;
        let ctrl = GetAsyncKeyState(VK_CONTROL as i32) < 0;
        let v = k.vkCode as u16;
        if v == VK_LWIN || v == VK_RWIN || alt && (v == VK_TAB || v == VK_ESCAPE || v == VK_F4) || ctrl && v == VK_ESCAPE {
            return 1;
        }
    }
    CallNextHookEx(null_mut(), kode, wp, lp)
}

// ---------- Jendela ----------

unsafe extern "system" fn kumpul_monitor(_: HMONITOR, _: HDC, r: *mut RECT, lp: LPARAM) -> BOOL {
    (*(lp as *mut Vec<RECT>)).push(*r);
    1
}

fn tampilkan() {
    let p = a();
    unsafe {
        let mut mon: Vec<RECT> = Vec::new();
        EnumDisplayMonitors(null_mut(), null(), Some(kumpul_monitor), &mut mon as *mut _ as LPARAM);
        let utama = mon.iter().position(|r| r.left == 0 && r.top == 0).unwrap_or(0);
        if mon.is_empty() {
            return;
        }
        for h in p.latar.drain(..) {
            DestroyWindow(h);
        }
        for (i, r) in mon.iter().enumerate() {
            let (l, t) = (r.right - r.left, r.bottom - r.top);
            if i != utama {
                let n = w("RehatLatar");
                let h = CreateWindowExW(WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE, n.as_ptr(), n.as_ptr(), WS_POPUP, r.left, r.top, l, t, null_mut(), null_mut(), inst(), null());
                ShowWindow(h, SW_SHOWNOACTIVATE);
                p.latar.push(h);
                continue;
            }
            if p.hwnd.is_null() {
                p.hwnd = CreateWindowExW(WS_EX_TOPMOST | WS_EX_TOOLWINDOW, w("RehatUtama").as_ptr(), w("Rehat").as_ptr(), WS_POPUP | WS_CLIPCHILDREN, r.left, r.top, l, t, null_mut(), null_mut(), inst(), null());
                buat_edit();
            }
            SetWindowPos(p.hwnd, HWND_TOPMOST, r.left, r.top, l, t, SWP_SHOWWINDOW);
            let (lf, tf) = (l as f64, t as f64);
            p.s = (lf / 1100.0).min(tf / 800.0).min(GetDpiForWindow(p.hwnd).max(96) as f64 / 96.0 * 1.6);
            p.gx = (lf - LEBAR * p.s) / 2.0;
            p.gy = (tf - TINGGI * p.s) / 2.0;
        }
        p.tampil = true;
        p.riwayat = riwayat(p.t);
        ganti_layar(p.layar);
        ke_depan();
    }
}

fn sembunyikan() {
    let p = a();
    if p.tampil {
        p.tampil = false;
        p.layar = Layar::Blokir;
        unsafe {
            ShowWindow(p.hwnd, SW_HIDE);
            for h in p.latar.drain(..) {
                DestroyWindow(h);
            }
        }
    }
}

fn ke_depan() {
    let p = a();
    unsafe {
        for &h in p.latar.iter().chain(Some(&p.hwnd)) {
            SetWindowPos(h, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
        }
        let depan = GetForegroundWindow();
        if depan != p.hwnd {
            // Windows membatasi pindah fokus dari aplikasi lain; menumpang antrean inputnya mengatasi itu.
            let (dia, aku) = (GetWindowThreadProcessId(depan, null_mut()), GetCurrentThreadId());
            let sambung = dia != 0 && dia != aku && AttachThreadInput(aku, dia, 1) != 0;
            SetForegroundWindow(p.hwnd);
            if sambung {
                AttachThreadInput(aku, dia, 0);
            }
            SetFocus(if p.layar == Layar::Alasan { p.edit } else { p.hwnd });
        }
    }
}

fn jendela_atur() {
    let p = a();
    unsafe {
        let gaya = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX;
        p.hwnd = CreateWindowExW(0, w("RehatUtama").as_ptr(), w("Rehat").as_ptr(), gaya, CW_USEDEFAULT, CW_USEDEFAULT, 400, 400, null_mut(), null_mut(), inst(), null());
        let dpi = GetDpiForWindow(p.hwnd).max(96);
        p.s = dpi as f64 / 96.0;
        let mut r = RECT { left: 0, top: 0, right: (ATUR_L * p.s) as i32, bottom: (ATUR_T * p.s) as i32 };
        AdjustWindowRectExForDpi(&mut r, gaya, 0, 0, dpi);
        let (l, t) = (r.right - r.left, r.bottom - r.top);
        let mut kerja: RECT = core::mem::zeroed();
        SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut kerja as *mut _ as _, 0);
        let gelap: i32 = 1;
        DwmSetWindowAttribute(p.hwnd, 20, &gelap as *const _ as _, 4);
        DwmSetWindowAttribute(p.hwnd, 35, &bgr(LATAR) as *const _ as _, 4);
        SetWindowPos(p.hwnd, null_mut(), (kerja.left + kerja.right - l) / 2, (kerja.top + kerja.bottom - t) / 2, l, t, SWP_SHOWWINDOW);
        p.tampil = true;
    }
}

fn pesan(judul: &str, isi: &str) {
    let p = a();
    unsafe {
        if p.pesan.is_null() {
            let n = w("RehatPesan");
            p.pesan = CreateWindowExW(WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE, n.as_ptr(), n.as_ptr(), WS_POPUP, 0, 0, 10, 10, null_mut(), null_mut(), inst(), null());
            let bulat: i32 = 2;
            DwmSetWindowAttribute(p.pesan, 33, &bulat as *const _ as _, 4);
        }
        p.pesan_teks = (judul.to_string(), isi.to_string());
        p.pesan_sampai = p.t + 10;
        p.pesan_s = GetDpiForWindow(p.pesan).max(96) as f64 / 96.0;
        let (l, t, m) = ((PESAN_L * p.pesan_s) as i32, (PESAN_T * p.pesan_s) as i32, (16.0 * p.pesan_s) as i32);
        let mut k: RECT = core::mem::zeroed();
        SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut k as *mut _ as _, 0);
        SetWindowPos(p.pesan, HWND_TOPMOST, k.right - l - m, k.bottom - t - m, l, t, SWP_SHOWWINDOW | SWP_NOACTIVATE);
        InvalidateRect(p.pesan, null(), 0);
    }
}

fn segarkan() {
    let p = a();
    if p.tampil {
        unsafe { InvalidateRect(p.hwnd, null(), 0) };
    }
}
fn segarkan_kotak(k: Kotak) {
    let p = a();
    let r = RECT {
        left: (k.x * p.s + p.gx) as i32 - 6, top: (k.y * p.s + p.gy) as i32 - 6,
        right: ((k.x + k.l) * p.s + p.gx) as i32 + 7, bottom: ((k.y + k.t) * p.s + p.gy) as i32 + 7,
    };
    unsafe { InvalidateRect(p.hwnd, &r, 0) };
}
fn segarkan_tombol() {
    for b in tombol(a()) {
        segarkan_kotak(b.k);
    }
}

fn ganti_layar(l: Layar) {
    let p = a();
    p.layar = l;
    p.hover = None;
    p.fokus = None;
    p.yakin_mati = 0;
    unsafe {
        if l == Layar::Alasan {
            let k = KOTAK_EDIT;
            let (px, py) = (18.0, 13.0);
            SetWindowPos(
                p.edit, null_mut(), ((k.x + px) * p.s + p.gx) as i32, ((k.y + py) * p.s + p.gy) as i32,
                ((k.l - 2.0 * px) * p.s) as i32, ((k.t - 2.0 * py) * p.s) as i32, SWP_SHOWWINDOW | SWP_NOZORDER,
            );
            if !p.font_edit.is_null() {
                DeleteObject(p.font_edit);
            }
            p.font_edit = font(Huruf::Biasa, 19.0 * p.s);
            SendMessageW(p.edit, WM_SETFONT, p.font_edit as usize, 1);
            SetFocus(p.edit);
        } else if !p.edit.is_null() {
            SetFocus(p.hwnd);
            ShowWindow(p.edit, SW_HIDE);
        }
    }
    segarkan();
}

unsafe fn buat_edit() {
    let p = a();
    let gaya = WS_CHILD | (ES_MULTILINE | ES_AUTOVSCROLL) as u32;
    p.edit = CreateWindowExW(0, w("EDIT").as_ptr(), null(), gaya, 0, 0, 10, 10, p.hwnd, null_mut(), inst(), null());
    SendMessageW(p.edit, EM_LIMITTEXT, 160, 0);
    p.edit_asli = SetWindowLongPtrW(p.edit, GWLP_WNDPROC, proc_edit as *const () as isize);
}
fn isi_edit() -> String {
    let mut b = vec![0u16; 400];
    unsafe { GetWindowTextW(a().edit, b.as_mut_ptr(), 399) };
    dari_w(&b)
}

// ---------- Aksi ----------

fn lakukan(aksi: Aksi) {
    let p = a();
    let contoh = p.mode == Mode::Contoh;
    let t = sekarang();
    match aksi {
        Aksi::Matikan => {
            if p.yakin_mati == 0 {
                p.yakin_mati = t + 5;
                return segarkan_tombol();
            }
            if contoh {
                return keluar();
            }
            p.yakin_mati = 0;
            catat(t, "mati", 0, "");
            // Tanpa paksaan: Windows tetap menanyakan dokumen yang belum disimpan.
            jalankan(&format!("{} /s /t 0", alat_sistem("shutdown.exe")), false);
            segarkan_tombol();
        }
        Aksi::Simpan => {
            if contoh {
                return keluar();
            }
            p.data.malam_simpan = p.data.jadwal.malam(t);
            catat(t, "simpan", SIMPAN / 60, "");
            beri_izin(t, SIMPAN);
        }
        Aksi::KeAlasan => ganti_layar(Layar::Alasan),
        Aksi::Kembali => ganti_layar(Layar::Blokir),
        Aksi::Pilih(i) => {
            p.pilihan = i;
            segarkan_tombol();
        }
        Aksi::Tunggu => {
            p.alasan = p.alasan.split_whitespace().collect::<Vec<_>>().join(" ");
            p.siap_pada = t + if contoh { 8 } else { PILIHAN[p.pilihan].1 * 60 };
            p.t = t;
            ganti_layar(Layar::Tunggu);
        }
        Aksi::Batal => {
            if !contoh {
                catat(t, "batal", PILIHAN[p.pilihan].0, &p.alasan);
            }
            kosongkan_alasan();
            ganti_layar(Layar::Blokir);
        }
        Aksi::Buka => {
            if t < p.siap_pada {
                return;
            }
            if contoh {
                return keluar();
            }
            let menit = PILIHAN[p.pilihan].0;
            catat(t, "buka", menit, &p.alasan);
            kosongkan_alasan();
            beri_izin(t, menit * 60);
        }
        Aksi::Geser(selesai, d) => {
            let v = if selesai { &mut p.rancangan.selesai } else { &mut p.rancangan.mulai };
            *v = (*v + d).rem_euclid(1440);
            p.kabar.clear();
            segarkan();
        }
        Aksi::Terapkan => terapkan(t),
        Aksi::Contoh => {
            jalankan(&format!("\"{}\" /contoh", exe_ini()), false);
        }
        Aksi::Nonaktif => {
            if p.data.jadwal.memblokir(t) {
                return keluar();
            }
            p.data.aktif = false;
            p.data.nanti = None;
            p.data.simpan();
            lepas_jadwal();
            kabari_penjaga();
            p.kabar = "Rehat dinonaktifkan. Laptop tidak akan diblokir.".to_string();
            segarkan();
        }
    }
}

fn kosongkan_alasan() {
    a().alasan.clear();
    a().pilihan = 0;
    unsafe { SetWindowTextW(a().edit, w("").as_ptr()) };
}

fn beri_izin(t: i64, detik: i64) {
    let p = a();
    p.data.izin = t + detik;
    p.data.simpan();
    p.peringatan = 0;
    detak();
}

fn terapkan(t: i64) {
    let p = a();
    if !p.rancangan.sah() {
        return;
    }
    if p.data.aktif && p.data.jadwal.memblokir(t) {
        return keluar(); // jendela ini dibuka sebelum jam blokir lalu dibiarkan
    }
    // Pakai data terbaru, siapa tahu penjaga baru menulisnya.
    p.data = Data::muat();
    p.data.ubah(p.rancangan, t);
    p.data.aktif = true;
    let j = p.data.jadwal;
    p.kabar = if !pasang_exe() || !p.data.simpan() {
        "Gagal menyimpan ke folder Rehat. Coba buka ulang aplikasinya."
    } else if !pasang_jadwal(j.mulai, j.panjang()) {
        "Tersimpan, tapi Task Scheduler menolak jadwalnya."
    } else if p.data.nanti.is_some() {
        "Tersimpan. Karena lebih longgar, baru berlaku besok."
    } else {
        "Tersimpan dan sudah aktif."
    }
    .to_string();
    kabari_penjaga();
    jalankan(&format!("\"{}\" /jaga", exe_terpasang()), false);
    segarkan();
}

fn kabari_penjaga() {
    unsafe {
        let mut h = null_mut();
        let n = w("RehatJaga");
        loop {
            h = FindWindowExW(null_mut(), h, n.as_ptr(), null());
            if h.is_null() {
                break;
            }
            if h != a().jaga {
                PostMessageW(h, WM_APP, 0, 0);
            }
        }
    }
}

// ---------- Prosedur jendela ----------

unsafe extern "system" fn proc_jaga(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match m {
        WM_TIMER => detak(),
        WM_APP => {
            if a().mode == Mode::Jaga {
                a().data = Data::muat();
                a().peringatan = 0;
                detak();
            }
        }
        WM_DISPLAYCHANGE => {
            if a().tampil && a().mode != Mode::Atur {
                tampilkan();
            }
        }
        _ => return DefWindowProcW(h, m, wp, lp),
    }
    0
}

unsafe extern "system" fn proc_latar(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if m == WM_CLOSE { 0 } else { DefWindowProcW(h, m, wp, lp) }
}

unsafe extern "system" fn proc_pesan(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match m {
        WM_ERASEBKGND => 1,
        WM_PAINT => {
            let p = a();
            lukis(h, p.pesan_s, 0.0, 0.0, |k| gambar_pesan(k, &p.pesan_teks.0, &p.pesan_teks.1, fase_bulan(p.t)));
            0
        }
        WM_LBUTTONUP => {
            ShowWindow(h, SW_HIDE);
            a().pesan_sampai = 0;
            0
        }
        _ => DefWindowProcW(h, m, wp, lp),
    }
}

/// Tab untuk pindah, Enter diabaikan (alasan cukup satu paragraf).
unsafe extern "system" fn proc_edit(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if m == WM_KEYDOWN && (wp as u16 == VK_TAB || wp as u16 == VK_ESCAPE) {
        SetFocus(a().hwnd);
        SendMessageW(a().hwnd, m, wp, lp);
        return 0;
    }
    if m == WM_CHAR && (wp == 9 || wp == 13 || wp == 10 || wp == 27) {
        return 0;
    }
    CallWindowProcW(core::mem::transmute::<isize, WNDPROC>(a().edit_asli), h, m, wp, lp)
}

unsafe extern "system" fn proc_utama(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if APP.is_none() {
        return DefWindowProcW(h, m, wp, lp);
    }
    let p = a();
    let di_bawah = |lp: LPARAM| {
        let (x, y) = ((lp & 0xFFFF) as i16 as f64, (lp >> 16 & 0xFFFF) as i16 as f64);
        let (x, y) = ((x - p.gx) / p.s, (y - p.gy) / p.s);
        tombol(a()).into_iter().find(|b| b.aktif && b.k.memuat(x, y)).map(|b| b.aksi)
    };
    match m {
        WM_ERASEBKGND => return 1,
        WM_PAINT => {
            lukis(h, p.s, p.gx, p.gy, |k| gambar_layar(k, a()));
            return 0;
        }
        WM_MOUSEMOVE => {
            let baru = di_bawah(lp);
            if baru != p.hover {
                p.hover = baru;
                segarkan_tombol();
            }
            let mut e = TRACKMOUSEEVENT { cbSize: core::mem::size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: h, dwHoverTime: 0 };
            TrackMouseEvent(&mut e);
            return 0;
        }
        WM_MOUSELEAVE_ => {
            if p.hover.take().is_some() {
                segarkan_tombol();
            }
            return 0;
        }
        WM_SETCURSOR if p.hover.is_some() && wp as HWND == h && lp & 0xFFFF == HTCLIENT as isize => {
            SetCursor(LoadCursorW(null_mut(), IDC_HAND));
            return 1;
        }
        WM_LBUTTONUP => {
            if let Some(x) = di_bawah(lp) {
                p.fokus = None;
                lakukan(x);
            }
            return 0;
        }
        WM_KEYDOWN => {
            let v = wp as u16;
            let bisa: Vec<Aksi> = tombol(p).into_iter().filter(|b| b.aktif).map(|b| b.aksi).collect();
            if v == VK_TAB && !bisa.is_empty() {
                let mundur = GetKeyState(VK_SHIFT as i32) < 0;
                let n = bisa.len();
                let kini = p.fokus.and_then(|f| bisa.iter().position(|&x| x == f));
                let di_edit = p.layar == Layar::Alasan;
                p.fokus = match (kini, mundur) {
                    (None, false) => Some(bisa[0]),
                    (None, true) => Some(bisa[n - 1]),
                    (Some(i), false) if i + 1 < n => Some(bisa[i + 1]),
                    (Some(i), true) if i > 0 => Some(bisa[i - 1]),
                    _ if di_edit => {
                        SetFocus(p.edit);
                        None
                    }
                    (Some(_), false) => Some(bisa[0]),
                    (Some(_), true) => Some(bisa[n - 1]),
                };
                segarkan_tombol();
            } else if (v == VK_RETURN || v == VK_SPACE) && lp & (1 << 30) == 0 {
                if let Some(f) = p.fokus.filter(|f| bisa.contains(f)) {
                    lakukan(f);
                }
            } else if v == VK_ESCAPE && p.mode == Mode::Contoh {
                keluar();
            }
            return 0;
        }
        WM_COMMAND if (wp >> 16) as u32 == EN_CHANGE => {
            let lama = alasan_cukup(&p.alasan);
            p.alasan = isi_edit();
            if lama != alasan_cukup(&p.alasan) {
                segarkan();
            }
            return 0;
        }
        WM_CTLCOLOREDIT => {
            SetTextColor(wp as HDC, bgr(TEKS));
            SetBkColor(wp as HDC, bgr(PERMUKAAN));
            return p.kuas_edit as LRESULT;
        }
        WM_SETFOCUS if p.layar == Layar::Alasan && p.fokus.is_none() && !p.edit.is_null() => {
            SetFocus(p.edit);
            return 0;
        }
        WM_DPICHANGED if p.mode == Mode::Atur => {
            let r = &*(lp as *const RECT);
            p.s = (wp & 0xFFFF) as f64 / 96.0;
            SetWindowPos(h, null_mut(), r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOZORDER);
            segarkan();
            return 0;
        }
        WM_CLOSE => {
            // Layar blokir tidak bisa ditutup, jendela lain bisa.
            if p.mode != Mode::Jaga {
                keluar();
            }
            return 0;
        }
        _ => {}
    }
    DefWindowProcW(h, m, wp, lp)
}
#[allow(non_upper_case_globals)]
const WM_MOUSELEAVE_: u32 = 0x02A3;
