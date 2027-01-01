//! Pengganti pustaka standar Rust: alokasi memori dan penanganan panic.
use crate::sistem::dari_w;
use alloc::string::String;
use core::alloc::{GlobalAlloc, Layout};
use windows_sys::Win32::System::{Environment::GetCommandLineW, Memory::*, Threading::ExitProcess};

struct Heap;
unsafe impl GlobalAlloc for Heap {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        HeapAlloc(GetProcessHeap(), 0, l.size()) as _
    }
    unsafe fn dealloc(&self, p: *mut u8, _: Layout) {
        HeapFree(GetProcessHeap(), 0, p as _);
    }
    unsafe fn realloc(&self, p: *mut u8, _: Layout, n: usize) -> *mut u8 {
        HeapReAlloc(GetProcessHeap(), 0, p as _, n) as _
    }
}
#[global_allocator]
static HEAP: Heap = Heap;

#[panic_handler]
fn panik(_: &core::panic::PanicInfo) -> ! {
    unsafe { ExitProcess(3) }
}

/// Pustaka `alloc` bawaan rustup merujuk simbol ini. Tidak pernah dipanggil, karena panic = "abort".
#[no_mangle]
extern "C" fn rust_eh_personality() {}

pub unsafe fn baris_perintah() -> String {
    let p = GetCommandLineW();
    let mut n = 0;
    while *p.add(n) != 0 {
        n += 1;
    }
    dari_w(core::slice::from_raw_parts(p, n))
}
