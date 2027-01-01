<div align="center">

<img src="docs/ikon.png" width="96" alt="Rehat icon">

# Rehat

**Your laptop needs sleep too.**

A tiny Windows app that covers your screen at night, then asks: *why does it need to open?*

[Download](https://github.com/rayaamrullah/rehat/releases/latest) · [Bahasa Indonesia](README.md)

</div>

![Rehat's block screen: a moon travels along an arc from 21:00 to 04:00](docs/blokir.png)

*Rehat* is Indonesian for "take a rest". The moon travels from your start time to your end time, and its shape follows the real lunar phase. The interface is in Indonesian only.

## How it works

When the time comes, you get three choices:

- **Shut down** (*Matikan komputer*): always available.
- **Save first** (*Simpan dulu*): opens the screen for 5 minutes, once a night.
- **Unlock** (*Buka blokir*): write a reason, wait, then it opens.

The longer you ask for, the longer you wait: 2 minutes for 15, 5 minutes for 30, and 15 minutes for 60. The 60-minute option works once every 7 days. Your last reason is shown again each time you try to unlock.

Stricter schedules apply at once. Looser ones start the next day.

## Light

- One exe of about 140 KB. No installer, no admin rights.
- Doesn't run during the day. Task Scheduler opens it 10 minutes before bedtime.
- About 16 MB of RAM while the screen is up, measured on Windows in GitHub Actions.
- Written in Rust (`no_std`) directly on Win32.
- Never uses the internet. All data stays on your laptop.

## Getting started

1. Download `Rehat.exe` from the [releases page](https://github.com/rayaamrullah/rehat/releases/latest).
2. Open it and click **Lihat contoh** to preview the screen. Press Esc to leave.
3. Set your hours and click **Aktifkan**.

To stop using it, open it outside the blocked hours and click **Nonaktifkan**. If anything gets stuck, press Ctrl+Alt+Del and sign out or shut down.

> [!WARNING]
> **Antivirus software may flag Rehat.** Windows Security once quarantined it as a trojan on the author's own laptop. The app is unsigned, holds back keys such as Alt+Tab while the block screen is up, and comes back if it is killed. We suspect that pattern is the trigger, but Microsoft has not confirmed it. If in doubt, read the code and build it yourself. Don't turn off your antivirus.

## Vibe coded

This project is **vibe coded**. The idea, rules and decisions are [Raya's](https://github.com/rayaamrullah). The code was written by Claude, Anthropic's AI, through conversation.

The time rules have unit tests, and the main flows were tried in an emulator (Wine). Use on real Windows 11 has been brief. Treat it as a personal project, not a finished product.

## Build

You need [Rust](https://rustup.rs) and MinGW-w64 (for `gcc` and `windres`).

```sh
rustup target add x86_64-pc-windows-gnu
cargo build --release --target x86_64-pc-windows-gnu
```

## License

[MIT](LICENSE)
