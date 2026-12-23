// whiskyVI, 2026-12-22. GPL-3.0-or-later.
use serde::{Deserialize, Serialize};
use crate::i18n::t;
use std::{
    env, fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::{SystemTime, UNIX_EPOCH},
};
pub type Answer<T> = Result<T, String>;
pub const KOFI: &str = "https://ko-fi.com/whiskyvi";
pub const WIN: bool = cfg!(target_os = "windows");
const OUTPUTS: [&str; 5] = ["1280x720", "1664x936", "1920x1080", "2560x1440", "monitor"];
const SCALERS: [&str; 4] = ["default", "dlss", "fsr", "xess"];
const QUALITY: [&str; 4] = ["quality", "balanced", "performance", "native"];
const FPS: [i64; 4] = [30, 40, 60, 0];
const FILTERS: [&str; 3] = ["linear", "fsr", "nis"];
const SCREENS: [&str; 3] = ["1920x1080", "2560x1440", "3840x2160"];

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub program: String,
    pub gamescope: bool,
    pub filter: i32,
    pub screen: i32,
    pub vodka: String,
    pub game: String,
    pub ko: String,
    pub resolution: i32,
    pub scaler: i32,
    pub quality: i32,
    pub fps: i32,
    pub measure: bool,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            game: String::new(),
            program: String::new(),
            gamescope: false,
            filter: 0,
            screen: 0,
            ko: KOFI.into(),
            vodka: String::new(),
            resolution: 0,
            scaler: 0,
            quality: 0,
            fps: 2,
            measure: true,
        }
    }
}
pub fn base() -> Answer<PathBuf> {
    let p = if WIN {
        env::var_os("APPDATA").map(PathBuf::from)
    } else {
        env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .or_else(|| env::var_os("HOME").map(|p| PathBuf::from(p).join(".config")))
    };
    Ok(p.filter(|p| p.is_absolute())
        .ok_or(t("config_dir"))?
        .join("whiskyVI"))
}
pub fn ko_url(raw: &str) -> Option<String> {
    let input = raw.trim();
    // Accept a public handle or its complete URL, always open a single page on ko-fi.com.
    let user = if let Some(slug) = input.strip_prefix("https://ko-fi.com/") {
        slug.trim_end_matches('/')
    } else {
        input
    };
    if user.is_empty()
        || user.len() > 64
        || !user
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
    {
        return None;
    }
    Some(format!("https://ko-fi.com/{user}"))
}
pub fn stamp() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
}
pub fn private_file(path: &Path, data: &[u8]) -> Answer<()> {
    let mut open = fs::OpenOptions::new();
    open.create_new(true).write(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        open.mode(0o600);
    }
    let mut out = open
        .open(path)
        .map_err(|e| format!("{} • {e}", path.display()))?;
    out.write_all(data)
        .and_then(|_| out.sync_all())
        .map_err(|e| e.to_string())
}
impl Settings {
    pub fn read() -> Answer<Self> {
        let file = base()?.join("launcher.toml");
        let mut settings: Self = match fs::read_to_string(&file) {
            Ok(text) => toml::from_str(&text)
                .map_err(|_| t("invalid_config"))?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Self::default(),
            Err(e) => return Err(e.to_string()),
        };
        // Ignore old engine choices. Never turn a saved folder into a command.
        if settings.scaler == 4 {
            settings.scaler = 0;
        }
        if !WIN && settings.resolution == 4 {
            settings.resolution = 0;
        }
        settings.valid()?;
        Ok(settings)
    }
    pub fn valid(&self) -> Answer<()> {
        for (v, n) in [
            (self.filter, FILTERS.len()),
            (self.screen, SCREENS.len()),
            (self.resolution, OUTPUTS.len()),
            (self.scaler, SCALERS.len()),
            (self.quality, QUALITY.len()),
            (self.fps, FPS.len()),
        ] {
            if v < 0 || v as usize >= n {
                return Err(t("bad_graphics").into());
            }
        }
        if [&self.game, &self.program, &self.vodka]
            .iter()
            .any(|s| s.contains(['\n', '\r', '\0']))
        {
            return Err(t("bad_path").into());
        }
        Ok(())
    }
    pub fn save(&self) -> Answer<()> {
        self.valid()?;
        if !self.ko.trim().is_empty() && ko_url(&self.ko).is_none() {
            return Err(t("bad_ko").into());
        }
        let b = base()?;
        fs::create_dir_all(&b).map_err(|e| e.to_string())?;
        let text = toml::to_string_pretty(self).map_err(|e| e.to_string())?;
        let dst = b.join("launcher.toml");
        let temp = b.join(format!("launcher-{}-{}.tmp", std::process::id(), stamp()));
        private_file(&temp, text.as_bytes())?;
        fs::rename(&temp, &dst).map_err(|e| e.to_string())
    }
    pub fn config(&self, windows: bool) -> Answer<String> {
        self.valid()?;
        let mut profile = toml::Table::new();
        profile.insert("format".into(), "whiskyVI/1".into());
        profile.insert("platform".into(), if windows { "windows" } else { "linux" }.into());
        profile.insert("resolution".into(), OUTPUTS[self.resolution as usize].into());
        profile.insert("fps".into(), FPS[self.fps as usize].into());
        if windows {
            profile.insert("upscaler".into(), SCALERS[self.scaler as usize].into());
            profile.insert("quality".into(), QUALITY[self.quality as usize].into());
        } else {
            profile.insert("gamescope".into(), self.gamescope.into());
            profile.insert("filter".into(), FILTERS[self.filter as usize].into());
            profile.insert("screen".into(), SCREENS[self.screen as usize].into());
        }
        toml::to_string_pretty(&profile).map_err(|e| e.to_string())
    }
}

pub fn quiet(cmd: &mut Command) -> &mut Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    cmd.stdin(Stdio::null())
}
pub struct Launch {
    pub cmd: Command,
    pub dir: PathBuf,
    pub info: String,
}
/// Compatibility front ends accept a directory or the path to the title.
/// Selecting an executable on the command line never starts it by itself.
pub fn game_folder(p: &Path) -> PathBuf {
    if p.file_name()
        .is_some_and(|f| f.eq_ignore_ascii_case("game_scarlett_master.exe"))
    {
        p.parent().unwrap_or(p).to_owned()
    } else {
        p.to_owned()
    }
}
pub fn is_vodka(path: &Path) -> bool {
    path.is_absolute()
        && path
            .file_name()
            .is_some_and(|x| x.eq_ignore_ascii_case("vodka.exe"))
}

// Optional, separately installed Windows D3D12 runtime. Use discrete argv values
// and child-only environment overrides. Never invoke cmd, PowerShell or the title.
#[cfg(any(windows, test))]
fn vodka_command(s: &Settings, game: &Path, exe: &Path) -> Answer<Command> {
    s.valid()?;
    if !is_vodka(exe) {
        return Err(t("pick_vodka").into());
    }
    let install = exe.parent().ok_or(t("pick_vodka"))?;
    let mut cmd = Command::new(exe);
    quiet(&mut cmd)
        .current_dir(install)
        .arg("run")
        .arg(game.join("game_scarlett_master.exe"))
        .args(["--execute", "--console", "series-s"]);
    let scale = ["off", "dlss", "fsr", "xess"]
        .get(s.scaler as usize)
        .ok_or(t("bad_graphics"))?;
    cmd.env("LARP_UPSCALER", scale)
        .env("LARP_FRAME_GENERATION", "off");
    if s.scaler != 0 {
        cmd.env(
            "LARP_UPSCALER_SCALE",
            ["0.6666666666666666", "0.58", "0.5", "1.0"][s.quality as usize],
        );
    } else {
        cmd.env_remove("LARP_UPSCALER_SCALE");
    }
    if s.resolution < 4 {
        cmd.env("LARP_RESOLUTION", OUTPUTS[s.resolution as usize]);
    } else {
        cmd.env_remove("LARP_RESOLUTION");
    }
    if s.fps < 3 {
        cmd.env("LARP_FRAME_RATE", ["30", "40", "60"][s.fps as usize]);
    } else {
        cmd.env_remove("LARP_FRAME_RATE");
    }
    for (name, path) in [
        ("LARP_DLSS_PATH", "dlss"),
        ("LARP_FSR_PATH", "fsr"),
        ("LARP_XESS_PATH", "xess"),
        ("LARP_STREAMLINE_DIR", "streamline"),
    ] {
        let dir = install.join(path);
        if dir.is_dir() {
            cmd.env(name, dir);
        }
    }
    Ok(cmd)
}
#[cfg(not(target_os = "linux"))]
fn prepare_vodka(s: &Settings, game: &Path) -> Answer<Launch> {
    let exe = Path::new(&s.vodka);
    if !exe.is_file() || !is_vodka(exe) {
        return Err(
            t("pick_vodka").into(),
        );
    }
    let cmd = vodka_command(s, game, exe)?;
    let root = exe.parent().ok_or(t("pick_vodka"))?;
    let extra: &[&str] = match s.scaler {
        1 => &["dlss/nvngx_dlss.dll"],
        2 => &[
            "fsr/amd_fidelityfx_loader_dx12.dll",
            "fsr/amd_fidelityfx_upscaler_dx12.dll",
        ],
        3 => &["xess/libxess.dll"],
        _ => &[],
    };
    for file in ["D3D12/D3D12Core.dll"].iter().chain(extra) {
        if !root.join(file).is_file() {
            return Err(format!(
                "{} {file}. VODKA → System → Runtimes.", t("missing")
            ));
        }
    }
    let report = serde_json::json!({"mode":"VODKA","file":exe,"folder":game,"console":"series-s"});
    record(s, cmd, report, t("vodka_ok"))
}

fn record(s: &Settings, cmd: Command, report: serde_json::Value, info: &str) -> Answer<Launch> {
    let parent = base()?.join("sessoes");
    fs::create_dir_all(&parent).map_err(|e| e.to_string())?;
    let dir = parent.join(format!("{}-{}", stamp(), std::process::id()));
    fs::create_dir(&dir).map_err(|e| e.to_string())?;
    private_file(&dir.join("verificacao.json"), report.to_string().as_bytes())?;
    private_file(&dir.join("perfil.toml"), s.config(WIN)?.as_bytes())?;
    Ok(Launch { cmd, dir, info: info.into() })
}

#[cfg(any(target_os = "linux", test))]
fn linux_command(s: &Settings, exe: &Path, wrapper: Option<&Path>) -> Answer<Command> {
    s.valid()?;
    if !exe.is_absolute() {
        return Err(t("pick_linux").into());
    }
    let mut cmd = if s.gamescope {
        let scope = wrapper.ok_or_else(|| t("no_scope").to_owned())?;
        let (width, height) = OUTPUTS[s.resolution as usize].split_once('x').ok_or(t("bad_graphics"))?;
        let (ow, oh) = SCREENS[s.screen as usize].split_once('x').unwrap();
        if s.resolution > 2 + s.screen || (s.filter != 0 && s.resolution == 2 + s.screen) {
            return Err(t("bad_screen").into());
        }
        let mut cmd = Command::new(scope);
        cmd.args(["-w", width, "-h", height, "-W", ow, "-H", oh]);
        if s.fps < 3 {
            cmd.arg("-r").arg(FPS[s.fps as usize].to_string());
        }
        if s.filter != 0 {
            cmd.args(["-F", FILTERS[s.filter as usize]]);
        }
        cmd.arg("--").arg(exe);
        cmd
    } else {
        Command::new(exe)
    };
    quiet(&mut cmd).current_dir(exe.parent().ok_or(t("pick_linux"))?);
    Ok(cmd)
}

#[cfg(target_os = "linux")]
fn prepare_linux(s: &Settings) -> Answer<Launch> {
    use std::{io::Read, os::unix::fs::MetadataExt};
    let selected = Path::new(&s.program);
    if !selected.is_absolute() || !selected.is_file() {
        return Err(t("pick_linux").into());
    }
    let exe = selected.canonicalize().map_err(|e| e.to_string())?;
    let meta = exe.metadata().map_err(|e| e.to_string())?;
    let own = fs::metadata("/proc/self/exe").map_err(|e| e.to_string())?;
    if meta.mode() & 0o111 == 0 || (own.ino(), own.dev()) == (meta.ino(), meta.dev()) {
        return Err(t("not_elf").into());
    }
    let mut header = [0u8; 20];
    let mut file = fs::File::open(&exe).map_err(|e| e.to_string())?;
    if file.read_exact(&mut header).is_err()
        || &header[..6] != b"\x7fELF\x02\x01"
        || !matches!(u16::from_le_bytes([header[16], header[17]]), 2 | 3)
        || header[18..20] != [62, 0]
    {
        return Err(t("not_elf").into());
    }
    let scope = if s.gamescope {
        ["/usr/bin/gamescope", "/usr/local/bin/gamescope"].into_iter().map(Path::new)
            .find(|p| p.is_file() && p.metadata().is_ok_and(|m| m.mode() & 0o111 != 0))
    } else { None };
    let cmd = linux_command(s, &exe, scope)?;
    let report = serde_json::json!({"mode":"linux","file":exe,"gamescope":scope});
    record(s, cmd, report, t("linux_ok"))
}

pub fn prepare(s: &Settings) -> Answer<Launch> {
    s.valid()?;
    #[cfg(target_os = "linux")]
    { prepare_linux(s) }
    #[cfg(not(target_os = "linux"))]
    {
        let game = game_folder(Path::new(&s.game));
        if !game.is_absolute() || !game.is_dir() {
            return Err(t("pick_folder").into());
        }
        for file in ["game_scarlett_master.exe", "shaders.rpf"] {
            if !game.join(file).is_file() {
                return Err(format!("{} {file}", t("missing")));
            }
        }
        prepare_vodka(s, &game)
    }
}

#[derive(Debug, Clone)]
pub struct Gpu {
    pub name: String,
    pub id: String,
    pub total: u32,
    pub used: u32,
    pub driver: String,
}
pub fn parse_gpu(text: &str) -> Option<Gpu> {
    text.lines()
        .filter_map(|row| {
            let f = row.split(',').map(str::trim).collect::<Vec<_>>();
            if f.len() != 5 {
                return None;
            }
            let pci =
                u32::from_str_radix(f[1].trim_start_matches("0x").trim_start_matches("0X"), 16)
                    .ok()?;
            if pci & 65535 != 0x10de {
                return None;
            }
            let total = f[2].parse().ok()?;
            let used = f[3].parse().ok()?;
            if total == 0 || used > total {
                return None;
            }
            Some(Gpu {
                name: f[0].trim_start_matches("NVIDIA ").to_string(),
                id: format!("10de:{:04x}", pci >> 16),
                total,
                used,
                driver: f[4].to_string(),
            })
        })
        .max_by_key(|gpu| gpu.total)
}
pub fn probe() -> Option<Gpu> {
    #[cfg(windows)]
    let path = PathBuf::from(env::var_os("SystemRoot")?).join("System32/nvidia-smi.exe");
    #[cfg(not(windows))]
    let path = PathBuf::from("nvidia-smi");
    let out = quiet(&mut Command::new(path))
        .args([
            "--query-gpu=name,pci.device_id,memory.total,memory.used,driver_version",
            "--format=csv,noheader,nounits",
        ])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    parse_gpu(&String::from_utf8_lossy(&out.stdout))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn kofi_is_compiled_in_and_can_be_disabled() {
        let defaults = Settings::default();
        assert_eq!(
            ko_url(&defaults.ko).as_deref(),
            Some("https://ko-fi.com/whiskyvi")
        );
        let saved: Settings = toml::from_str("ko = ''").unwrap();
        assert!(ko_url(&saved.ko).is_none());
    }
    #[test]
    fn parses_only_the_game_executable_as_a_folder_argument() {
        assert_eq!(
            game_folder(Path::new("/tmp/Uma pasta/GAME_SCARLETT_MASTER.exe")),
            PathBuf::from("/tmp/Uma pasta")
        );
        assert_eq!(
            game_folder(Path::new("/foo/other.exe")),
            PathBuf::from("/foo/other.exe")
        );
    }
    #[test]
    fn windows_command_passes_one_path_and_separate_graphics_values() {
        let s = Settings {
            scaler: 1,
            quality: 1,
            ..Default::default()
        };
        let game = Path::new("/test/GTA 6 & mais");
        let exe_path = std::env::temp_dir().join("my vodka").join("vodka.exe");
        let exe = exe_path.as_path();
        let cmd = vodka_command(&s, game, exe).unwrap();
        assert_eq!(cmd.get_program(), exe.as_os_str());
        let args = cmd.get_args().collect::<Vec<_>>();
        assert_eq!(args.len(), 5);
        assert_eq!(args[1], game.join("game_scarlett_master.exe").as_os_str());
        assert_eq!(args[2], "--execute");
        assert_eq!(args[4], "series-s");
        let env = cmd
            .get_envs()
            .map(|(k, v)| (k.to_str().unwrap(), v.and_then(|v| v.to_str())))
            .collect::<std::collections::BTreeMap<_, _>>();
        assert_eq!(env["LARP_UPSCALER"], Some("dlss"));
        assert_eq!(env["LARP_UPSCALER_SCALE"], Some("0.58"));
        assert_eq!(env["LARP_RESOLUTION"], Some("1280x720"));
        assert_eq!(env["LARP_FRAME_RATE"], Some("60"));
        assert!(vodka_command(&s, game, Path::new("/tmp/other.exe")).is_err());
        assert!(vodka_command(&Settings { scaler: 4, ..s }, game, exe).is_err());
    }
    #[test]
    fn vodka_maps_all_modes_and_keeps_engine_defaults() {
        for (scaler, expected) in ["off", "dlss", "fsr", "xess"].iter().enumerate() {
            let s = Settings {
                scaler: scaler as i32,
                fps: 3,
                resolution: 4,
                ..Default::default()
            };
            let exe = std::env::temp_dir().join("vodka.exe");
            let cmd = vodka_command(&s, &std::env::temp_dir(), &exe).unwrap();
            let pairs = cmd
                .get_envs()
                .map(|(k, v)| (k.to_str().unwrap(), v.and_then(|v| v.to_str())))
                .collect::<std::collections::BTreeMap<_, _>>();
            assert_eq!(pairs["LARP_UPSCALER"], Some(*expected));
            assert_eq!(pairs["LARP_FRAME_GENERATION"], Some("off"));
            assert_eq!(pairs["LARP_FRAME_RATE"], None);
            assert_eq!(pairs["LARP_RESOLUTION"], None);
            assert_eq!(pairs["LARP_UPSCALER_SCALE"].is_none(), scaler == 0);
        }
    }
    #[test]
    fn ko_must_be_a_single_page_on_the_right_host() {
        assert_eq!(
            ko_url(" https://ko-fi.com/Exemplo_1/ ").as_deref(),
            Some("https://ko-fi.com/Exemplo_1")
        );
        assert_eq!(
            ko_url("  whiskyvi  ").as_deref(),
            Some("https://ko-fi.com/whiskyvi")
        );
        for bad in [
            "whiskyvi/a",
            "alguém@exemplo.pt",
            "",
            "https://ko-fi.com/",
            "https://ko-fi.com.example/p",
            "https://ko-fi.com/@other",
            "file:///a",
            "https://ko-fi.com/p?x=1",
            "https://ko-fi.com/../a",
        ] {
            assert!(ko_url(bad).is_none());
        }
    }
    #[test]
    fn largest_dedicated_memory_wins() {
        let gpu=parse_gpu("NVIDIA RTX 4090, 0x268410DE, 24576, 2222, 601.1\nNVIDIA GeForce RTX 4060 Laptop GPU, 0x28A010DE, 8188, 384, 601.1").unwrap();
        assert_eq!(gpu.id, "10de:2684");
        assert_eq!(gpu.used, 2222);
        for row in [
            "",
            "NVIDIA, 0x001110de, N/A, 2222, 600",
            "A, 0xff001002, 32, 8, 0",
            "N, 0x000110de, 2, 3, 1",
        ] {
            assert!(parse_gpu(row).is_none());
        }
    }
    #[test]
    fn exports_have_no_personal_or_machine_data() {
        let s = Settings { game: "/data/private".into(), vodka: "/private/user".into(),
            program: "/private/other".into(), ..Settings::default() };
        for platform in [false,true] {
            let text = s.config(platform).unwrap();
            assert!(!text.contains("/private/") && !text.contains("/data/"));
            let profile = text.parse::<toml::Table>().unwrap();
            assert_eq!(profile["fps"].as_integer(),Some(60));
            assert_eq!(profile.contains_key("gamescope"), !platform);
        }
    }

    #[test]
    fn no_automatic_linux_target() {
        let legacy: Settings = toml::from_str("game = '/tmp/folder'\nengine = 0").unwrap();
        assert!(legacy.program.is_empty() && !legacy.gamescope);
        assert!(linux_command(&legacy, Path::new("relative"), None).is_err());
    }

    #[test]
    fn invalid_paths_and_indices_are_refused() {
        assert!(Settings { program: "a\nb".into(), ..Default::default() }.valid().is_err());
        assert!(Settings { vodka: "bad\0name".into(), ..Default::default() }.valid().is_err());
        for i in [-1, 4, 123456] {
            assert!(Settings { quality: i, ..Default::default() }.config(true).is_err());
            assert!(Settings { filter: i, ..Default::default() }.config(false).is_err());
        }
    }

    #[test]
    fn linux_direct_uses_no_shell_or_extra_arguments() {
        let exe = env::temp_dir().join("a game & spaces");
        let cmd = linux_command(&Settings::default(),&exe,None).unwrap();
        assert_eq!(cmd.get_program(),exe.as_os_str());
        assert_eq!(cmd.get_args().len(),0);
        assert_eq!(cmd.get_current_dir(),exe.parent());
    }

    #[test]
    fn gamescope_applies_scale_and_fps_only_when_requested() {
        let s = Settings { gamescope: true, filter: 1, ..Default::default() };
        let exe = env::temp_dir().join("a game & spaces");
        let scope = env::temp_dir().join("gamescope");
        assert!(linux_command(&s,&exe,None).is_err());
        let cmd = linux_command(&s,&exe,Some(&scope)).unwrap();
        assert_eq!(cmd.get_program(),scope.as_os_str());
        let args: Vec<_> = cmd.get_args().map(|x|x.to_string_lossy().into_owned()).collect();
        assert_eq!(args[..13].iter().map(String::as_str).collect::<Vec<_>>(),vec!["-w","1280","-h","720","-W","1920","-H","1080","-r","60","-F","fsr","--"]);
        assert_eq!(args[13],exe.to_string_lossy().as_ref());
        let too_small = Settings {resolution: 2, ..s.clone()};
        assert!(linux_command(&too_small,&exe,Some(&scope)).is_err());
        let unlimited = Settings { filter: 2, fps: 3, ..s };
        let cmd = linux_command(&unlimited,&exe,Some(&scope)).unwrap();
        assert!(!cmd.get_args().any(|v|v=="-r"));
        assert!(cmd.get_args().any(|v|v=="nis"));
    }
}
