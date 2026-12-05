# CLAUDE.md — Recoil in Rust

Hand-over for future sessions. What is done and what is open: **PLAN.md** (keep it current).

## Goal

A native port of Recoil (YEAR) with recomp_kit: the player's own EXE recompiled to native
code (Cranelift), Windows and DirectX in Rust (`win32` crate), playable on Windows and Linux.
Only code is shared; players supply their own game files. **Never commit anything derived
from the EXE** (translated code, extracted data). `game_files/` is git-ignored. Function
boundaries (`data/functions.json`) and our notes by address (`data/symbols.txt`) are fine.

## The user

- New to reverse engineering; explain in plain words, give a recommendation, not a survey.
- Speaks German; works in short sessions and watches usage limits.
- Confirm before anything outward-facing or destructive (pushing, deleting).
- Clean Rust first, performance later.
- The GPU is never the limit with this old game: a low frame rate is CPU side (game code,
  our code, draw calls, driver). Measure (recomp_kit GUIDE 8a).
- Better than the original: glitches are fixed whether or not the original has them.
- No environment variables for what the user tests by hand (cheat keys: Cargo feature
  `cheats`, never in a release; settings: menu or registry). Replay the user's recordings with
  exactly their settings.

## How it works

- The framework, copied from recomp_kit into `crates/` (`recomp`: discovery, lifter, JIT,
  runtime; `win32`: the Windows layer; `tools`: `rtools`). This project's own copy: change it
  freely, with a test for the lifter (`crates/recomp/tests/`). recomp_kit's docs/GUIDE.md is
  the way through a new port, docs/LESSONS.md the known traps. A fix that other games need
  too: also into recomp_kit (ask the user).
- `src/lib.rs`: `Identity` (names, paths, registry key, CD) and `impl Game` (functions,
  self-modifying code, hooks, extensions), `GAME`; `src/main.rs` only runs it.
- `launcher/`: `rustcoil-launcher` (egui 0.38, a crate and workspace of its own, uses the
  `rustcoil` lib and `win32`; after future_rust_cop's launcher, its own look in `theme.rs`:
  the game's mood (dark steel, red, orange) but none of its menus' shapes (user, 2026-12-05:
  the first try copied the main menu's layout too closely): title head, tabs in a row,
  steel panels with two cut corners, black page panel with a faint grid, Michroma (OFL); no
  picture of the game). Its settings pages are `Game::options` (rows of bindings left out: they need the
  running game), changed through `advapi32` into registry.txt (`platform::set_game_dir`).
  The CD image chosen: REG_SZ `CdImage` (`cdaudio::set_cd_image`); Play runs `rustcoil <image>`
  when the game or its music is not there yet (`setup::game_exe_from`, `setup::music`). Backups in
  `rustcoil-backups` beside it (`saves.rs`). Its version in `launcher/Cargo.toml` too.
- `src/hooks.rs`: game functions replaced by Rust (`call_original` runs the game's own).
- `data/symbols.txt`: what we know about the game's functions and data, by address.
- Switches (prefix `RUSTCOIL_`): `TRACE_API=1` every import call, `TRACE_MSG=1` window
  messages, `WATCH=1` where the game is every 2 s, `SHOT=file.png` screenshots,
  `INPUT="5000:click@320,240 8000:Enter"` scripted input, `RECORD=file.txt` records input,
  `NO_VIDEO=1`, `WINDOW=1280x960`, `COUNT=file` calls per function, `SAMPLE=1` profile and
  frames a second every 2 s, `PROF=1` time in imports, `UNPACED=1` pictures unbraked (to measure).

## Known facts about the game

Details and the history: PLAN.md, section "Learned".

- Game files: the CD image (.cue + 5 .bin) is in `game_files/`; the game only in an
  InstallShield 5 cab (`rtools iso <bin> --extract <dir>`, `rtools iscab data1.cab --extract
  <dir>`). `game_files/Recoil` = the cab's groups; `game_files/Video` = the CD's Video folder.
- EXE: `recoil3dfx.exe` (Glide 2), an MFC 4.2 application. `Game::dlls` loads MSVCRT.DLL,
  MSVCP50.DLL, mfc42.dll (own bases) and messages.dll (at 0x5f300000; it wants 0x10000000,
  inside our heap). They are compiled with the EXE (`platform/module.rs`).
- CD check: drive D:, label `RECOIL`, `D:\video\intro_01.avi` (patched to pass at 0x42e78a:
  runs without videos). DirectX 6 check at 0x40c38d.
- Setup (`crates/win32/src/setup.rs`): from a CD image (.cue/.bin, .iso, .img, .mdf), a copied
  CD (both: data1.cab unpacked, `Identity::cab_left_out`) or an installed game folder.
- Launcher: the main window (GAMEBMP + menu) is skipped. The hook on CRecoilApp::Run (0x442d50,
  `src/hooks.rs`) posts WM_COMMAND Card 1 (0x9c72), 640x480 (0x209), Start (0x68).
- Fonts: built by the game with GDI text into a DIB (`platform/text.rs`, Eurostile .ttf).
- Videos: AVI through the game's own Video for Windows calls (`platform/avi.rs`): Cinepak
  (`platform/cinepak.rs`: logo, menu pumps) and Indeo 5 (`crates/indeo`, an FFmpeg port under
  LGPL-2.1-or-later: keep it a crate of its own). CD music: taken once
  from the .cue/.bin as Ogg Vorbis into `game_files/Music` (`crates/win32/src/music.rs`, at every
  start while missing, ~5 s); MCI cdaudio plays only these (`platform/cdaudio.rs`).
- The game writes `recoil.err` / `recoil.out` in its folder.
- Test run: `target\release\rustcoil.exe game_files\Recoil\recoil3dfx.exe` with
  `RUSTCOIL_SHOT=...{t}.png`; it reaches the main menu in about 50 s (no video).

## Next steps

See PLAN.md. Now: playing further missions, saving and loading; high resolution, widescreen,
gamepad, release.
