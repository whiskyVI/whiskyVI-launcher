#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
// whiskyVI · Linux and Windows launcher · GPL-3.0-or-later · 2026-12-22
mod i18n;
mod launch;
use i18n::t;
use launch::*;
use slint::ComponentHandle;
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    thread,
    time::{Duration, Instant},
};
slint::include_modules!();

fn read(w: &Launcher) -> Settings {
    Settings {
        program: w.get_program().trim().to_owned(),
        gamescope: w.get_gamescope(),
        filter: w.get_filter(),
        screen: w.get_screen(),
        vodka: w.get_vodka().to_string(),
        game: w.get_game().trim().to_owned(),
        ko: w.get_ko().trim().to_owned(),
        resolution: w.get_resolution(),
        scaler: w.get_scaler(),
        quality: w.get_quality(),
        fps: w.get_fps(),
        measure: w.get_measure(),
    }
}
fn display(w: &Launcher, s: &Settings) {
    w.set_program(s.program.as_str().into());
    w.set_gamescope(s.gamescope);
    w.set_filter(s.filter);
    w.set_screen(s.screen);
    w.set_vodka(s.vodka.as_str().into());
    w.set_game(s.game.as_str().into());
    w.set_ko(s.ko.as_str().into());
    w.set_resolution(s.resolution);
    w.set_scaler(s.scaler);
    w.set_quality(s.quality);
    w.set_fps(s.fps);
    w.set_measure(s.measure);
}
fn note(w: &Launcher, s: &str, tone: i32) {
    w.set_note(s.into());
    w.set_tone(tone);
}
fn report(w: &Launcher, r: Answer<String>) {
    match r {
        Ok(t) => note(w, &t, 2),
        Err(e) => note(w, &e, 1),
    }
}
fn gpu(w: &Launcher, g: Option<Gpu>, peak: u32) {
    if let Some(g) = g {
        w.set_gpu(g.name.into());
        w.set_vram(
            if peak > 0 {
                format!("{} MiB   ·   {} {} MiB", g.used, t("peak"), peak)
            } else {
                format!("{} / {} MiB", g.used, g.total)
            }
            .into(),
        );
        w.set_usage(g.used as f32 / g.total as f32);
    } else {
        w.set_gpu(t("no_gpu").into());
        w.set_vram(t("no_smi").into());
        w.set_usage(0.);
    }
}
fn advice(s: &Settings, windows: bool) -> &'static str {
    if windows {
        if s.vodka.is_empty() { t("windows_help") } else { t("vodka_keys") }
    } else if s.gamescope {
        t("scope_help")
    } else {
        t("direct_help")
    }
}
fn browse(w: &Launcher) {
    let picker = rfd::FileDialog::new();
    if WIN {
        let mut dialog = picker.set_title(t("pick_folder"));
        let path = PathBuf::from(w.get_game().as_str());
        if path.is_dir() {
            dialog = dialog.set_directory(path);
        }
        if let Some(folder) = dialog.pick_folder() {
            w.set_game(folder.to_string_lossy().as_ref().into());
            note(w, t("selected"), 0);
        }
    } else if let Some(file) = picker.set_title(t("pick_linux")).pick_file() {
        if let Some(path) = file.to_str() {
            w.set_program(path.into());
            note(w, t("selected"), 0);
        } else {
            note(w, t("bad_path"), 1);
        }
    }
}
fn export(s: &Settings) -> Answer<String> {
    let Some(file) = rfd::FileDialog::new()
        .set_title(t("export"))
        .set_file_name("perfil-whiskyVI.toml")
        .save_file()
    else {
        return Ok(t("cancel").into());
    };
    // Share only graphics options. Real paths belong to private session files.
    private_file(&file, s.config(WIN)?.as_bytes())?;
    Ok(t("exported").into())
}
fn open_logs() -> Answer<String> {
    let dir = base()?.join("sessoes");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    #[cfg(windows)]
    let mut cmd = std::process::Command::new(
        PathBuf::from(std::env::var_os("SystemRoot").ok_or(t("no_windows"))?)
            .join("explorer.exe"),
    );
    #[cfg(not(windows))]
    let mut cmd = std::process::Command::new("xdg-open");
    let _ = cmd
        .arg(&dir)
        .spawn()
        .map_err(|e| format!("{} · {e}", dir.display()))?;
    Ok(t("opened").into())
}

fn session(w: &slint::Weak<Launcher>, s: &Settings, kind: i32) -> Answer<String> {
    let first = probe();
    let selected = first.as_ref().map(|g| g.id.clone());
    let _ = w.upgrade_in_event_loop(move |ui| gpu(&ui, first, 0));
    let mut start = prepare(s)?;
    if kind == 2 {
        return Ok(start.info);
    }
    let _ = w.upgrade_in_event_loop(move |ui| {
        note(
            &ui,
            t("starting"),
            0,
        )
    });
    let log = fs::File::create_new(start.dir.join("motor.log")).map_err(|e| e.to_string())?;
    let copy = log.try_clone().map_err(|e| e.to_string())?;
    let mut cmd = start
        .cmd
        .stdout(log)
        .stderr(copy)
        .spawn()
        .map_err(|e| e.to_string())?;
    let mut measurements = if s.measure {
        fs::File::create_new(start.dir.join("vram.csv")).ok()
    } else {
        None
    };
    if let Some(f) = &mut measurements {
        let _ = writeln!(
            f,
            "tempo_s,vram_total_usada_mib,capacidade_mib,driver,plataforma,dispositivo"
        );
    }
    let clock = Instant::now();
    let mut peak = 0u32;
    let mut last = None;
    let done = loop {
        if let Some(code) = cmd.try_wait().map_err(|e| e.to_string())? {
            break code;
        }
        if s.measure
            && selected.is_some()
            && last.is_none_or(|t: Instant| t.elapsed() >= Duration::from_secs(2))
        {
            last = Some(Instant::now());
            if let Some(g) = probe().filter(|g| Some(&g.id) == selected.as_ref()) {
                peak = peak.max(g.used);
                if let Some(f) = &mut measurements {
                    let _ = writeln!(
                        f,
                        "{:.2},{},{},{},{},{}",
                        clock.elapsed().as_secs_f32(),
                        g.used,
                        g.total,
                        g.driver,
                        if WIN { "windows" } else { "linux" }, g.id
                    );
                }
                let _ = w.upgrade_in_event_loop(move |ui| gpu(&ui, Some(g), peak));
            }
        }
        thread::sleep(Duration::from_millis(350));
    };
    if !done.success() {
        return Err(format!("{} ({done}) · motor.log", t("stopped")));
    }
    if peak != 0 {
        Ok(format!("{} · {} {peak} MiB", t("done"),t("peak")))
    } else {
        Ok(t("no_samples").into())
    }
}
fn handle(w: &Launcher, kind: i32) {
    let s = read(w);
    match kind {
        11 if WIN && !w.get_busy() => {
            if let Some(file) = rfd::FileDialog::new()
                .set_title(t("pick_vodka"))
                .add_filter("VODKA", &["exe"])
                .pick_file()
            {
                if !is_vodka(&file) {
                    note(w, t("pick_vodka"), 1);
                    return;
                }
                w.set_vodka(file.to_string_lossy().as_ref().into());
                note(
                    w,
                    t("selected"),
                    0,
                );
            }
        }
        9 if !w.get_busy() => note(w, advice(&s, w.get_win()), 0),
        10 => w.set_ko_preview(ko_url(&s.ko).unwrap_or_default().into()),
        0 => browse(w),
        1 => report(
            w,
            s.save().map(|_| {
                w.set_saved_ko(w.get_ko());
                t("saved").into()
            }),
        ),
        2 | 3 => {
            if w.get_busy() {
                return;
            }
            w.set_busy(true);
            note(w, t("checking"), 0);
            let weak = w.as_weak();
            thread::spawn(move || {
                let result = session(&weak, &s, kind);
                let _ = weak.upgrade_in_event_loop(move |ui| {
                    ui.set_busy(false);
                    report(&ui, result);
                });
            });
        }
        5 => report(w, export(&s)),
        6 => report(w, open_logs()),
        7 | 8 => {
            let url = if kind == 8 {
                Some("https://ko-fi.com/".to_owned())
            } else {
                ko_url(&s.ko)
            };
            if let Some(link) = url {
                if let Err(e) = webbrowser::open(&link) {
                    note(w, &e.to_string(), 1);
                }
            } else {
                w.set_options(true);
                note(w, t("bad_ko"), 1);
            }
        }
        _ => {}
    }
}
fn apply_preset(w: &Launcher, k: i32) {
    let old = read(w);
    let s = Settings {
        gamescope: !w.get_win(),
        resolution: if k == 2 { 1 } else { 0 },
        fps: if k == 0 { 0 } else { 2 },
        scaler: 0,
        quality: 0,
        filter: 0,
        screen: 0,
        ..old
    };
    display(w, &s);
    note(w, advice(&s, w.get_win()), 0)
}
fn wire(w: &Launcher) {
    w.on_translate(|key| t(key.as_str()).into());
    let weak = w.as_weak();
    w.on_profile(move |k| {
        if let Some(w) = weak.upgrade() {
            apply_preset(&w, k)
        }
    });
    let weak = w.as_weak();
    w.on_action(move |k| {
        if let Some(w) = weak.upgrade() {
            handle(&w, k)
        }
    });
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1);
    let first = args.next();
    if first.as_deref() == Some(std::ffi::OsStr::new("--version")) {
        println!("whiskyVI {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    if first.as_deref() == Some(std::ffi::OsStr::new("--preview")) {
        let dest = args.next().ok_or("whiskyVI --preview DIR [LANG]")?;
        if let Some(tag) = args.next() {
            i18n::preview_locale(&tag.to_string_lossy());
        }
        return preview(Path::new(&dest));
    }
    if first.as_deref() == Some(std::ffi::OsStr::new("--verificar")) {
        let mut s = Settings::read()?;
        if let Some(dir) = args.next() {
            let target = dir.to_string_lossy().to_string();
            if WIN { s.game = target; } else { s.program = target; }
        }
        match prepare(&s) {
            Ok(a) => println!("{}", a.info),
            Err(e) => {
                eprintln!("{e}");
                std::process::exit(1);
            }
        }
        return Ok(());
    }
    let w = Launcher::new()?;
    wire(&w);
    w.set_win(WIN);
    let s = Settings::read();
    let mut view = s.as_ref().cloned().unwrap_or_default();
    if let Some(arg) = first {
        let candidate = PathBuf::from(arg);
        if let Ok(absolute) = std::path::absolute(&candidate) {
            if WIN {
                let game = game_folder(&absolute);
                if game.is_dir() {
                    view.game = game.to_string_lossy().into_owned();
                }
            } else if absolute.is_file() {
                view.program = absolute.to_string_lossy().into_owned();
            }
        }
    }
    display(&w, &view);
    w.set_saved_ko(w.get_ko());
    w.set_ko_preview(ko_url(&view.ko).unwrap_or_default().into());
    note(&w, advice(&view, WIN), 0);
    if let Err(e) = s {
        note(&w, &e, 1);
    }
    let weak = w.as_weak();
    thread::spawn(move || {
        let g = probe();
        let _ = weak.upgrade_in_event_loop(move |w| gpu(&w, g, 0));
    });
    w.run()?;
    Ok(())
}

// Software-rendered frames exercise the actual UI on machines without a display.
// This mode never starts the engine and never fabricates hardware readings.
fn preview(dest: &Path) -> Result<(), Box<dyn std::error::Error>> {
    use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
    use std::rc::Rc;
    struct Headless(Rc<MinimalSoftwareWindow>);
    impl slint::platform::Platform for Headless {
        fn create_window_adapter(
            &self,
        ) -> Result<Rc<dyn slint::platform::WindowAdapter>, slint::PlatformError> {
            Ok(self.0.clone())
        }
    }
    fs::create_dir_all(dest)?;
    let surf = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    slint::platform::set_platform(Box::new(Headless(surf.clone())))?;
    surf.set_size(slint::PhysicalSize::new(902, 686));
    let w = Launcher::new()?;
    w.set_win(false);
    wire(&w);
    let s = Settings::default();
    private_file(&dest.join("language.txt"), i18n::code().as_bytes())?;
    display(&w, &s);
    w.set_saved_ko(w.get_ko());
    w.set_ko_preview(ko_url(&s.ko).unwrap_or_default().into());
    note(&w, advice(&s, w.get_win()), 0);
    gpu(&w, None, 0);
    w.show()?;
    for (stem, options) in [
        ("inicio", false),
        ("opcoes", true),
        ("win", false),
        ("win-opcoes", true),
    ] {
        w.set_win(stem.starts_with("win"));
        note(&w, advice(&s,w.get_win()), 0);
        w.set_options(options);
        slint::platform::update_timers_and_animations();
        let mut pixels = vec![slint::Rgb8Pixel::default(); 902 * 686];
        surf.request_redraw();
        surf.draw_if_needed(|r| {
            r.render(&mut pixels, 902);
        });
        let mut out = png::Encoder::new(
            fs::File::create_new(dest.join(format!("{stem}.png")))?,
            902,
            686,
        );
        out.set_color(png::ColorType::Rgb);
        out.set_depth(png::BitDepth::Eight);
        let bytes: Vec<u8> = pixels.into_iter().flat_map(|p| [p.r, p.g, p.b]).collect();
        out.write_header()?.write_image_data(&bytes)?;
    }
    for windows in [false, true] {
        w.set_win(windows);
        let os = if windows { "windows" } else { "linux" };
        display(&w, &s);
        for k in 0..=2 {
            w.invoke_profile(k);
            let preset = read(&w);
            private_file(&dest.join(format!("{os}-{k}.toml")), preset.config(windows)?.as_bytes())?;
        }
        for k in 0..(if windows { 4 } else { 3 }) {
            let profile = Settings {
                gamescope: !windows, scaler: if windows {k} else {0}, filter: if windows {0} else {k},
                ..Default::default()
            };
            private_file(&dest.join(format!("{os}-scale-{k}.toml")),profile.config(windows)?.as_bytes())?;
        }
    }
    w.hide()?;
    Ok(())
}
