//! The Windows shell: window, input, drawing and sound output.

use emberfront::ai::Difficulty;
use emberfront::app::{App, Key, Screen};
use emberfront::audio::{Synth, RATE};
use emberfront::data::{units_of, AGES};
use emberfront::game::{Action, Event, Side, SLOTS, TICK, UNIT_CAP};
use emberfront::gfx::{Canvas, H, W};

use std::cell::RefCell;
use std::mem::{size_of, zeroed};
use std::ptr::{null, null_mut};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::Media::Audio::*;
use windows_sys::Win32::Media::{timeBeginPeriod, timeEndPeriod};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::ProcessStatus::*;
use windows_sys::Win32::System::Threading::*;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

enum Input {
    Click(i32, i32),
    Move(i32, i32),
    Key(Key),
    Pan(i8),
}

/// State shared with the window procedure (same thread).
struct Shared {
    canvas: Canvas,
    inputs: Vec<Input>,
}

thread_local! {
    static SHARED: RefCell<Shared> =
        RefCell::new(Shared { canvas: Canvas::default(), inputs: Vec::new() });
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

/// Where the picture sits inside the client area: (x, y, width, height).
unsafe fn viewport(hwnd: HWND) -> (i32, i32, i32, i32) {
    let mut r: RECT = zeroed();
    GetClientRect(hwnd, &mut r);
    let (cw, ch) = (r.right.max(1), r.bottom.max(1));
    let (w, h) = if cw * H <= ch * W { (cw, cw * H / W) } else { (ch * W / H, ch) };
    ((cw - w) / 2, (ch - h) / 2, w.max(1), h.max(1))
}

unsafe fn present(hwnd: HWND, dc: HDC) {
    let (x, y, w, h) = viewport(hwnd);
    let mut r: RECT = zeroed();
    GetClientRect(hwnd, &mut r);
    let black = GetStockObject(BLACK_BRUSH) as HBRUSH;
    for bar in [
        RECT { left: 0, top: 0, right: r.right, bottom: y },
        RECT { left: 0, top: y + h, right: r.right, bottom: r.bottom },
        RECT { left: 0, top: y, right: x, bottom: y + h },
        RECT { left: x + w, top: y, right: r.right, bottom: y + h },
    ] {
        FillRect(dc, &bar, black);
    }
    let mut info: BITMAPINFO = zeroed();
    info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
    info.bmiHeader.biWidth = W;
    info.bmiHeader.biHeight = -H; // top-down
    info.bmiHeader.biPlanes = 1;
    info.bmiHeader.biBitCount = 32;
    info.bmiHeader.biCompression = BI_RGB;
    SetStretchBltMode(dc, COLORONCOLOR);
    SHARED.with_borrow(|s| {
        StretchDIBits(
            dc, x, y, w, h, 0, 0, W, H,
            s.canvas.px.as_ptr().cast(), &info, DIB_RGB_COLORS, SRCCOPY,
        );
    });
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let logical = || {
        let (vx, vy, vw, vh) = viewport(hwnd);
        let x = (lp & 0xffff) as i16 as i32;
        let y = ((lp >> 16) & 0xffff) as i16 as i32;
        ((x - vx) * W / vw, (y - vy) * H / vh)
    };
    let push = |i| SHARED.with_borrow_mut(|s| s.inputs.push(i));
    match msg {
        WM_DESTROY => {
            PostQuitMessage(0);
            0
        }
        WM_ERASEBKGND => 1,
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = zeroed();
            let dc = BeginPaint(hwnd, &mut ps);
            present(hwnd, dc);
            EndPaint(hwnd, &ps);
            0
        }
        WM_LBUTTONDOWN => {
            let (x, y) = logical();
            push(Input::Click(x, y));
            0
        }
        WM_MOUSEMOVE => {
            let (x, y) = logical();
            push(Input::Move(x, y));
            0
        }
        WM_KEYDOWN if matches!(wp as u16, VK_LEFT | VK_RIGHT) => {
            push(Input::Pan(if wp as u16 == VK_LEFT { -1 } else { 1 }));
            0
        }
        WM_KEYUP if matches!(wp as u16, VK_LEFT | VK_RIGHT) => {
            push(Input::Pan(0));
            0
        }
        // Releases are missed once focus goes, so stop scrolling.
        WM_KILLFOCUS => {
            push(Input::Pan(0));
            0
        }
        WM_KEYDOWN => {
            // Ignore auto-repeat.
            if lp & (1 << 30) == 0 {
                let key = match wp as u16 {
                    c @ 0x31..=0x38 => Some(Key::Digit((c - 0x30) as u8)),
                    c if c == VK_SPACE => Some(Key::Space),
                    c if c == VK_ESCAPE => Some(Key::Escape),
                    0x50 => Some(Key::Pause),
                    0x4d => Some(Key::Music),
                    0x4e => Some(Key::Sound),
                    0x55 => Some(Key::Upgrade),
                    0x53 => Some(Key::Sell),
                    0x45 => Some(Key::Evolve),
                    _ => None,
                };
                if let Some(k) = key {
                    push(Input::Key(k));
                }
            }
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

const BUFFERS: usize = 4;
const SAMPLES: usize = 735; // 33 ms

struct Audio {
    out: HWAVEOUT,
    synth: Arc<Mutex<Synth>>,
}

impl Audio {
    /// Start the sound thread. Returns None on a machine with no audio device.
    unsafe fn start() -> Option<Audio> {
        let event = CreateEventW(null(), 0, 0, null());
        let format = WAVEFORMATEX {
            wFormatTag: WAVE_FORMAT_PCM as u16,
            nChannels: 1,
            nSamplesPerSec: RATE,
            nAvgBytesPerSec: RATE * 2,
            nBlockAlign: 2,
            wBitsPerSample: 16,
            cbSize: 0,
        };
        let mut out: HWAVEOUT = zeroed();
        if waveOutOpen(&mut out, WAVE_MAPPER, &format, event as usize, 0, CALLBACK_EVENT) != 0 {
            return None;
        }
        let synth = Arc::new(Mutex::new(Synth::default()));
        let shared = synth.clone();
        // Handles are plain addresses, so pass them to the thread as numbers.
        let (out_addr, event_addr) = (out as usize, event as usize);
        std::thread::Builder::new()
            .stack_size(128 * 1024)
            .spawn(move || {
                let out = out_addr as HWAVEOUT;
                let mut data = vec![[0i16; SAMPLES]; BUFFERS];
                let mut headers: Vec<WAVEHDR> = (0..BUFFERS).map(|_| unsafe { zeroed() }).collect();
                for (h, d) in headers.iter_mut().zip(data.iter_mut()) {
                    h.lpData = d.as_mut_ptr().cast();
                    h.dwBufferLength = (SAMPLES * 2) as u32;
                    unsafe { waveOutPrepareHeader(out, h, size_of::<WAVEHDR>() as u32) };
                    h.dwFlags |= WHDR_DONE;
                }
                loop {
                    for (h, d) in headers.iter_mut().zip(data.iter_mut()) {
                        if unsafe { std::ptr::addr_of!(h.dwFlags).read_unaligned() } & WHDR_DONE == 0 {
                            continue;
                        }
                        if let Ok(mut s) = shared.lock() {
                            s.render(d);
                        }
                        h.dwFlags &= !WHDR_DONE;
                        unsafe { waveOutWrite(out, h, size_of::<WAVEHDR>() as u32) };
                    }
                    unsafe { WaitForSingleObject(event_addr as HANDLE, 200) };
                }
            })
            .ok()?;
        Some(Audio { out, synth })
    }
}

unsafe fn cpu_seconds() -> f64 {
    let (mut c, mut e, mut k, mut u): (FILETIME, FILETIME, FILETIME, FILETIME) =
        (zeroed(), zeroed(), zeroed(), zeroed());
    GetProcessTimes(GetCurrentProcess(), &mut c, &mut e, &mut k, &mut u);
    let t = |f: FILETIME| ((f.dwHighDateTime as u64) << 32 | f.dwLowDateTime as u64) as f64 / 1e7;
    t(k) + t(u)
}

/// Peak working set and peak private bytes, in MB.
unsafe fn peak_memory_mb() -> (f64, f64) {
    let mut m: PROCESS_MEMORY_COUNTERS = zeroed();
    m.cb = size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
    K32GetProcessMemoryInfo(GetCurrentProcess(), &mut m, m.cb);
    let mb = |b: usize| b as f64 / 1_048_576.0;
    (mb(m.PeakWorkingSetSize), mb(m.PeakPagefileUsage))
}

/// `--bench <seconds> <report file>`: fight a deliberately crowded battle,
/// then sit minimised, and write down what it cost.
struct Bench {
    seconds: f32,
    path: String,
    spawned: usize,
    peak_units: usize,
    started: Instant,
    cpu_at_start: f64,
}

impl Bench {
    fn from_args() -> Option<Bench> {
        let args: Vec<String> = std::env::args().collect();
        if args.get(1).map(String::as_str) != Some("--bench") {
            return None;
        }
        Some(Bench {
            seconds: args.get(2).and_then(|s| s.parse().ok()).unwrap_or(60.0),
            path: args.get(3).cloned().unwrap_or_else(|| "bench.txt".into()),
            spawned: 0,
            peak_units: 0,
            started: Instant::now(),
            cpu_at_start: unsafe { cpu_seconds() },
        })
    }

    /// Keep both armies full, defended and far from losing, cycling the ages.
    fn stoke(&mut self, app: &mut App) {
        if app.screen != Screen::Playing {
            app.start(Difficulty::Hard);
        }
        let age = (self.started.elapsed().as_secs_f32() / self.seconds * AGES as f32) as usize;
        let age = age.min(AGES - 1);
        for side in [Side::Player, Side::Enemy] {
            let p = &mut app.game.players[side.index()];
            if p.age != age {
                p.age = age;
                p.turrets = [None; SLOTS];
            }
            p.gold = 1_000_000;
            p.base_hp = p.base_max();
            p.unlocked_slots = SLOTS;
            for slot in 0..SLOTS {
                app.game.apply(side, Action::Build(slot, slot % 3));
            }
            while app.game.count(side) < UNIT_CAP {
                self.spawned += 1;
                let kinds = units_of(age);
                app.game.spawn(side, kinds.start + self.spawned % kinds.len());
                if let Some(u) = app.game.units.last_mut() {
                    u.x += side.dir() * (self.spawned * 37 % 340) as f32;
                }
            }
            app.game.apply(side, Action::Special);
        }
        // Look around the field while we're at it.
        app.cam = (self.started.elapsed().as_secs_f32() * 60.0) % 320.0;
        self.peak_units = self.peak_units.max(app.game.units.len());
    }
}

pub fn run() -> i32 {
    unsafe { run_inner() }
}

unsafe fn run_inner() -> i32 {
    SetProcessDPIAware();
    let instance = GetModuleHandleW(null());
    let class = wide("Emberfront");
    let mut wc: WNDCLASSW = zeroed();
    wc.lpfnWndProc = Some(wndproc);
    wc.hInstance = instance;
    wc.hCursor = LoadCursorW(null_mut(), IDC_ARROW);
    wc.hIcon = LoadIconW(null_mut(), IDI_APPLICATION);
    wc.lpszClassName = class.as_ptr();
    if RegisterClassW(&wc) == 0 {
        return 2;
    }

    // Largest whole-number scale that leaves room for the taskbar and title bar.
    let scale = ((GetSystemMetrics(SM_CXSCREEN) - 40) / W)
        .min((GetSystemMetrics(SM_CYSCREEN) - 100) / H)
        .clamp(1, 4);
    let mut r = RECT { left: 0, top: 0, right: W * scale, bottom: H * scale };
    AdjustWindowRect(&mut r, WS_OVERLAPPEDWINDOW, 0);
    let title = wide("Emberfront");
    let hwnd = CreateWindowExW(
        0, class.as_ptr(), title.as_ptr(), WS_OVERLAPPEDWINDOW,
        CW_USEDEFAULT, CW_USEDEFAULT, r.right - r.left, r.bottom - r.top,
        null_mut(), null_mut(), instance, null(),
    );
    if hwnd.is_null() {
        return 2;
    }
    ShowWindow(hwnd, SW_SHOW);

    let audio = Audio::start();
    let mut app = App::default();
    let mut bench = Bench::from_args();
    let mut sounds: Vec<Event> = Vec::with_capacity(64);
    let mut inputs: Vec<Input> = Vec::with_capacity(16);
    let mut msg: MSG = zeroed();
    let mut last = Instant::now();
    let mut owed = 0.0f32;
    let mut frame = 0u32;
    // Set while minimised: (game time, CPU seconds) on the way down.
    let mut asleep: Option<(f32, f64)> = None;
    let mut bench_result: Option<String> = None;
    let mut exit_code = 0;

    timeBeginPeriod(1);
    'main: loop {
        // With nothing to draw, block until Windows has something for us.
        if asleep.is_some() {
            if GetMessageW(&mut msg, null_mut(), 0, 0) <= 0 {
                break;
            }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
            if msg.message == WM_QUIT {
                break 'main;
            }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        let minimised = IsIconic(hwnd) != 0;
        match (minimised, asleep) {
            (true, None) => {
                asleep = Some((app.game.time, cpu_seconds()));
                timeEndPeriod(1);
                if let Some(a) = &audio {
                    waveOutPause(a.out);
                }
                if bench_result.is_some() {
                    SetTimer(hwnd, 1, 5000, None);
                }
                continue;
            }
            (true, Some((game_time, cpu))) => {
                // Only the benchmark sets this timer.
                if msg.message == WM_TIMER {
                    if let (Some(b), Some(report)) = (&bench, &bench_result) {
                        let used = cpu_seconds() - cpu;
                        let frozen = app.game.time == game_time;
                        let text = format!(
                            "{report}minimised for 5 s: {used:.3} s CPU, game paused: {frozen}\n"
                        );
                        if std::fs::write(&b.path, text).is_err() || !frozen {
                            exit_code = 1;
                        }
                    }
                    break;
                }
                continue;
            }
            (false, Some(_)) => {
                asleep = None;
                timeBeginPeriod(1);
                if let Some(a) = &audio {
                    waveOutRestart(a.out);
                }
                last = Instant::now();
            }
            (false, None) => {}
        }

        SHARED.with_borrow_mut(|s| std::mem::swap(&mut s.inputs, &mut inputs));
        for input in inputs.drain(..) {
            match input {
                Input::Click(x, y) => app.click(x, y),
                Input::Move(x, y) => app.mouse = (x, y),
                Input::Key(k) => app.key(k),
                Input::Pan(p) => app.pan = p,
            }
        }

        let now = Instant::now();
        // After a stall (dragging the window, say) don't fast-forward.
        owed = (owed + now.duration_since(last).as_secs_f32()).min(TICK * 4.0);
        last = now;
        let mut ticked = false;
        while owed >= TICK {
            owed -= TICK;
            if let Some(b) = bench.as_mut().filter(|_| bench_result.is_none()) {
                b.stoke(&mut app);
            }
            app.update(&mut sounds);
            ticked = true;
        }

        if let Some(a) = &audio {
            if let Ok(mut synth) = a.synth.lock() {
                synth.music_on = app.music_on;
                synth.sfx_on = app.sfx_on;
                for &e in &sounds {
                    synth.play(e);
                }
            }
        }
        sounds.clear();

        if ticked {
            frame = frame.wrapping_add(1);
            // Still screens only need a few frames a second.
            if app.screen == Screen::Playing || frame % 3 == 0 {
                SHARED.with_borrow_mut(|s| app.draw(&mut s.canvas));
                let dc = GetDC(hwnd);
                present(hwnd, dc);
                ReleaseDC(hwnd, dc);
            }
        }

        if let Some(b) = bench.as_ref().filter(|_| bench_result.is_none()) {
            let elapsed = b.started.elapsed().as_secs_f32();
            if elapsed >= b.seconds {
                let (ws, private) = peak_memory_mb();
                let cpu = (cpu_seconds() - b.cpu_at_start) / elapsed as f64 * 100.0;
                if ws > 50.0 {
                    exit_code = 1;
                }
                bench_result = Some(format!(
                    "battle: {elapsed:.0} s, up to {} units, audio device: {}\n\
                     peak working set: {ws:.1} MB (limit 50)\n\
                     peak private bytes: {private:.1} MB\n\
                     average CPU: {cpu:.1} % of one core\n",
                    b.peak_units,
                    if audio.is_some() { "yes" } else { "NONE" },
                ));
                ShowWindow(hwnd, SW_MINIMIZE);
                continue;
            }
        }

        let wait = ((TICK - owed) * 1000.0).max(1.0) as u32;
        MsgWaitForMultipleObjects(0, null(), 0, wait, QS_ALLINPUT);
    }
    exit_code
}
