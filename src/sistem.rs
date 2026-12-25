//! Pembungkus tipis Win32: waktu, berkas, proses, registri.
use alloc::{format, string::String, vec, vec::Vec};
use core::ptr::{null, null_mut};
use windows_sys::Win32::{
    Foundation::*, Storage::FileSystem::*, System::{Environment::*, LibraryLoader::*, Registry::*, SystemInformation::*, Threading::*, Time::*},
};

pub fn w(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}
pub fn dari_w(s: &[u16]) -> String {
    let n = s.iter().position(|&c| c == 0).unwrap_or(s.len());
    String::from_utf16_lossy(&s[..n])
}

/// Detik lokal sejak 1970.
pub fn sekarang() -> i64 {
    unsafe {
        let mut st: SYSTEMTIME = core::mem::zeroed();
        let mut ft: FILETIME = core::mem::zeroed();
        GetLocalTime(&mut st);
        SystemTimeToFileTime(&st, &mut ft);
        let t = ((ft.dwHighDateTime as i64) << 32 | ft.dwLowDateTime as i64) / 10_000_000 - 11_644_473_600;
        #[cfg(feature = "uji")]
        {
            static mut GESER: Option<i64> = None;
            if GESER.is_none() {
                GESER = Some(env("REHAT_WAKTU").parse::<i64>().map(|x| x - t).unwrap_or(0));
            }
            return t + GESER.unwrap();
        }
        #[cfg(not(feature = "uji"))]
        t
    }
}

pub fn env(nama: &str) -> String {
    let mut b = vec![0u16; 1024];
    let n = unsafe { GetEnvironmentVariableW(w(nama).as_ptr(), b.as_mut_ptr(), 1024) };
    if n == 0 || n >= 1024 { String::new() } else { dari_w(&b) }
}

pub fn exe_ini() -> String {
    let mut b = vec![0u16; 2048];
    unsafe { GetModuleFileNameW(null_mut(), b.as_mut_ptr(), 2047) };
    dari_w(&b)
}
pub fn map_rehat() -> String {
    format!("{}\\Rehat", env("LOCALAPPDATA"))
}
pub fn exe_terpasang() -> String {
    format!("{}\\Rehat.exe", map_rehat())
}

pub fn baca(jalur: &str) -> Option<Vec<u8>> {
    unsafe {
        let h = CreateFileW(w(jalur).as_ptr(), GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE, null(), OPEN_EXISTING, 0, null_mut());
        if h == INVALID_HANDLE_VALUE {
            return None;
        }
        let mut n = GetFileSize(h, null_mut());
        if n > 4_000_000 {
            n = 4_000_000;
        }
        let mut b = vec![0u8; n as usize];
        let mut dibaca = 0;
        ReadFile(h, b.as_mut_ptr(), n, &mut dibaca, null_mut());
        CloseHandle(h);
        b.truncate(dibaca as usize);
        Some(b)
    }
}

fn tulis_ke(jalur: &str, isi: &[u8], tambah: bool) -> bool {
    unsafe {
        let (akses, cara) = if tambah { (FILE_APPEND_DATA, OPEN_ALWAYS) } else { (GENERIC_WRITE, CREATE_ALWAYS) };
        let h = CreateFileW(w(jalur).as_ptr(), akses, FILE_SHARE_READ, null(), cara, 0, null_mut());
        if h == INVALID_HANDLE_VALUE {
            return false;
        }
        let mut n = 0;
        let ok = WriteFile(h, isi.as_ptr(), isi.len() as u32, &mut n, null_mut()) != 0;
        CloseHandle(h);
        ok
    }
}
/// Ditulis ke berkas sementara dulu, supaya data tidak rusak kalau laptop mati mendadak.
pub fn tulis(jalur: &str, isi: &[u8]) -> bool {
    let tmp = format!("{jalur}.tmp");
    tulis_ke(&tmp, isi, false)
        && unsafe { MoveFileExW(w(&tmp).as_ptr(), w(jalur).as_ptr(), MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH) != 0 }
}
pub fn tambahkan(jalur: &str, isi: &str) -> bool {
    tulis_ke(jalur, isi.as_bytes(), true)
}

/// Menjalankan program tanpa jendela. Kalau `tunggu`, mengembalikan kode keluarnya.
pub fn jalankan(perintah: &str, tunggu: bool) -> Option<u32> {
    unsafe {
        let mut si: STARTUPINFOW = core::mem::zeroed();
        si.cb = core::mem::size_of::<STARTUPINFOW>() as u32;
        let mut pi: PROCESS_INFORMATION = core::mem::zeroed();
        let mut cmd = w(perintah);
        if CreateProcessW(null(), cmd.as_mut_ptr(), null(), null(), 0, CREATE_NO_WINDOW, null(), null(), &si, &mut pi) == 0 {
            return None;
        }
        let mut kode = 0;
        if tunggu {
            WaitForSingleObject(pi.hProcess, 15_000);
            GetExitCodeProcess(pi.hProcess, &mut kode);
        }
        CloseHandle(pi.hThread);
        CloseHandle(pi.hProcess);
        Some(kode)
    }
}
pub fn alat_sistem(nama: &str) -> String {
    let mut b = [0u16; 300];
    unsafe { GetSystemDirectoryW(b.as_mut_ptr(), 299) };
    format!("\"{}\\{}\"", dari_w(&b), nama)
}

const KUNCI_RUN: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";

fn xml(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// Mendaftarkan jadwal harian dan pemeriksaan saat login. Tidak butuh akses admin.
pub fn pasang_jadwal(mulai: i64, panjang: i64) -> bool {
    let exe = exe_terpasang();
    let m = (mulai - 10).rem_euclid(1440);
    // Diulang tiap 5 menit: kalau aplikasinya dimatikan paksa, atau laptop baru bangun
    // dari sleep, ia muncul lagi. Kalau sudah berjalan, salinan kedua langsung keluar.
    let isi = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-16\"?>\r\n\
<Task version=\"1.2\" xmlns=\"http://schemas.microsoft.com/windows/2004/02/mit/task\">\
<RegistrationInfo><Description>Rehat: laptop istirahat di malam hari</Description></RegistrationInfo>\
<Triggers><CalendarTrigger><Repetition><Interval>PT5M</Interval><Duration>PT{}M</Duration><StopAtDurationEnd>false</StopAtDurationEnd></Repetition>\
<StartBoundary>2026-01-01T{:02}:{:02}:00</StartBoundary><Enabled>true</Enabled>\
<ScheduleByDay><DaysInterval>1</DaysInterval></ScheduleByDay></CalendarTrigger></Triggers>\
<Principals><Principal id=\"Author\"><UserId>{}\\{}</UserId><LogonType>InteractiveToken</LogonType><RunLevel>LeastPrivilege</RunLevel></Principal></Principals>\
<Settings><MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy><DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>\
<StopIfGoingOnBatteries>false</StopIfGoingOnBatteries><StartWhenAvailable>true</StartWhenAvailable><ExecutionTimeLimit>PT0S</ExecutionTimeLimit>\
<Enabled>true</Enabled></Settings>\
<Actions Context=\"Author\"><Exec><Command>{}</Command><Arguments>/jaga</Arguments></Exec></Actions></Task>",
        panjang + 10, m / 60, m % 60, xml(&env("USERDOMAIN")), xml(&env("USERNAME")), xml(&exe)
    );
    let jalur = format!("{}\\jadwal.xml", map_rehat());
    let mut b = vec![0xFFu8, 0xFE];
    for c in isi.encode_utf16() {
        b.extend_from_slice(&c.to_le_bytes());
    }
    let ok = tulis(&jalur, &b)
        && jalankan(&format!("{} /Create /F /TN Rehat /XML \"{}\"", alat_sistem("schtasks.exe"), jalur), true) == Some(0);
    let nilai = w(&format!("\"{exe}\" /jaga"));
    let reg = unsafe {
        RegSetKeyValueW(HKEY_CURRENT_USER, w(KUNCI_RUN).as_ptr(), w("Rehat").as_ptr(), REG_SZ, nilai.as_ptr() as _, nilai.len() as u32 * 2)
    } == 0;
    ok && reg
}
pub fn lepas_jadwal() {
    jalankan(&format!("{} /Delete /F /TN Rehat", alat_sistem("schtasks.exe")), true);
    unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, w(KUNCI_RUN).as_ptr(), w("Rehat").as_ptr()) };
}

/// Menyalin aplikasi ke folder tetap, supaya berkas di Downloads boleh dihapus.
pub fn pasang_exe() -> bool {
    let (dari, ke) = (exe_ini(), exe_terpasang());
    unsafe {
        CreateDirectoryW(w(&map_rehat()).as_ptr(), null());
        if dari.eq_ignore_ascii_case(&ke) || CopyFileW(w(&dari).as_ptr(), w(&ke).as_ptr(), 0) != 0 {
            return true;
        }
        // Salinan lama sedang berjalan: pakai saja yang ada.
        GetFileAttributesW(w(&ke).as_ptr()) != INVALID_FILE_ATTRIBUTES
    }
}
