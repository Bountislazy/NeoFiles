//! Neo File Manager — GPUI (gpui-kit) native file manager.
//! Tampilan mengikuti mockup Finder macOS tema terang dari Bagus:
//! sidebar Favorit/Lokasi/Tag, toolbar segmented Ikon/Daftar,
//! grid ikon besar, inspector kanan, status bar ramping.
#![recursion_limit = "1024"]

mod assets;
mod ui;

use ui::neo_icons::{
    badge_label_for_extension, neo_file_icon, neo_folder_icon, neo_image_thumbnail,
    neo_tag_chip, FileCategory, FolderKind, NeoTag, PathBufSource, StatusBadge,
};

use std::collections::{HashMap, HashSet};
#[cfg(unix)]
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::SystemTime;

use gpui_kit::base::{v_virtual_list, VirtualListScrollHandle};
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::assets::IconName;
use gpui_kit::prelude::*;
use gpui_kit::*;

// ------------------------------------------------------------------ tema
// Palet tema: (nama, gelap, surface, sidebar, low, high, teks, teks2,
// outline, aksen, aksen_container, seleksi_bg, seleksi_border, seleksi_teks)
pub(crate) struct Palette {
    pub name: &'static str, pub dark: bool,
    pub surface: u32, pub sidebar: u32, pub low: u32, pub high: u32,
    pub text: u32, pub text2: u32, pub outline: u32,
    pub accent: u32, pub accent_soft: u32,
    pub sel_bg: u32, pub sel_border: u32, pub sel_text: u32, pub folder: u32, pub card: u32,
}
const THEMES: &[Palette] = &[
    Palette { name: "macOS Sequoia Light", dark: false, surface: 0xffffff, sidebar: 0xececee, low: 0xf5f5f7, high: 0xe2e2e6, text: 0x1d1d1f, text2: 0x515154, outline: 0xd2d2d7, accent: 0x0066cc, accent_soft: 0xe5f1ff, sel_bg: 0xeff6ff, sel_border: 0x288eff, sel_text: 0x105ac2, folder: 0x3b99fc , card: 0xffffff },
    Palette { name: "macOS Graphite Dark", dark: true, surface: 0x1c1c1e, sidebar: 0x262629, low: 0x2c2c2e, high: 0x2c2c2e, text: 0xf5f5f7, text2: 0x98989d, outline: 0x38383a, accent: 0x0a84ff, accent_soft: 0x2e3a4d, sel_bg: 0x2e3a4d, sel_border: 0x0a84ff, sel_text: 0xbfe0ff, folder: 0x5ac8fa , card: 0x2c2c2e },
    Palette { name: "Nordic Frost", dark: false, surface: 0xeceff4, sidebar: 0xe5e9f0, low: 0xe8ecf3, high: 0xd8dee9, text: 0x2e3440, text2: 0x4c566a, outline: 0xd8dee9, accent: 0x5e81ac, accent_soft: 0xdbe5f2, sel_bg: 0xe0eaf6, sel_border: 0x5e81ac, sel_text: 0x3b567a, folder: 0x81a1c1 , card: 0xf8f9fb },
    Palette { name: "Catppuccin Latte", dark: false, surface: 0xeff1f5, sidebar: 0xe6e9ef, low: 0xe9ebf0, high: 0xdce0e8, text: 0x4c4f69, text2: 0x6c6f85, outline: 0xccd0da, accent: 0x1e66f5, accent_soft: 0xdbe7fe, sel_bg: 0xe1ebfe, sel_border: 0x1e66f5, sel_text: 0x1448b8, folder: 0x7287fd , card: 0xffffff },
    Palette { name: "Catppuccin Mocha", dark: true, surface: 0x1e1e2e, sidebar: 0x181825, low: 0x252538, high: 0x313244, text: 0xcdd6f4, text2: 0xa6adc8, outline: 0x45475a, accent: 0xcba6f7, accent_soft: 0x3a2f52, sel_bg: 0x3d3260, sel_border: 0xcba6f7, sel_text: 0xe8dcff, folder: 0x89b4fa , card: 0x252538 },
    Palette { name: "Tokyo Night", dark: true, surface: 0x1a1b26, sidebar: 0x16161e, low: 0x212234, high: 0x292e42, text: 0xc0caf5, text2: 0x8a93c0, outline: 0x292e42, accent: 0x7aa2f7, accent_soft: 0x26345c, sel_bg: 0x28365e, sel_border: 0x7aa2f7, sel_text: 0xd3e0ff, folder: 0x2ac3de , card: 0x212234 },
    Palette { name: "Gruvbox Warm Light", dark: false, surface: 0xfbf1c7, sidebar: 0xebdbb2, low: 0xf5e9c4, high: 0xe8d5a8, text: 0x3c3836, text2: 0x665c54, outline: 0xd5c4a1, accent: 0xaf3a03, accent_soft: 0xf3d9c2, sel_bg: 0xf7e3c8, sel_border: 0xaf3a03, sel_text: 0x7c2a02, folder: 0xd79921 , card: 0xfdf6e3 },
    Palette { name: "Dracula Midnight", dark: true, surface: 0x282a36, sidebar: 0x21222c, low: 0x2f3242, high: 0x3a3d52, text: 0xf8f8f2, text2: 0xb8bcd4, outline: 0x44475a, accent: 0xbd93f9, accent_soft: 0x3d3358, sel_bg: 0x413a5e, sel_border: 0xbd93f9, sel_text: 0xe4d7ff, folder: 0x8be9fd , card: 0x2f3242 },
    Palette { name: "Everforest Sage", dark: false, surface: 0xfdf6e3, sidebar: 0xefebd4, low: 0xf6f0da, high: 0xe5e0c4, text: 0x5c6a72, text2: 0x829181, outline: 0xd5d0b8, accent: 0x3a94c5, accent_soft: 0xd9ecf5, sel_bg: 0xe2f0e9, sel_border: 0x35a77c, sel_text: 0x1f6f50, folder: 0x35a77c , card: 0xfffdf7 },
    Palette { name: "Solarized Mist", dark: false, surface: 0xfdf6e3, sidebar: 0xf5eedb, low: 0xede4cc, high: 0xe4d9bc, text: 0x2c2b28, text2: 0x5c584f, outline: 0xddd3b8, accent: 0x0066cc, accent_soft: 0xdceeff, sel_bg: 0xdceeff, sel_border: 0x0066cc, sel_text: 0x004999, folder: 0x007aff, card: 0xfffdf7 },
];
static THEME_IX: std::sync::atomic::AtomicUsize =
    std::sync::atomic::AtomicUsize::new(0);
pub(crate) fn theme() -> &'static Palette {
    &THEMES[THEME_IX.load(std::sync::atomic::Ordering::Relaxed) % THEMES.len()]
}
fn set_theme(ix: usize) {
    THEME_IX.store(ix % THEMES.len(), std::sync::atomic::Ordering::Relaxed);
}
fn sync_kit_theme(cx: &mut App) {
    gpui_kit::component::Theme::change(
        if theme().dark { gpui_kit::component::ThemeMode::Dark }
        else { gpui_kit::component::ThemeMode::Light }, None, cx);
}
fn surface() -> Hsla { rgb(theme().surface).into() }
fn sidebar_bg() -> Hsla { rgb(theme().sidebar).into() }
fn container_low() -> Hsla { rgb(theme().low).into() }
fn container_high() -> Hsla { rgb(theme().high).into() }
fn on_surface() -> Hsla { rgb(theme().text).into() }
fn on_variant() -> Hsla { rgb(theme().text2).into() }
fn outline() -> Hsla { rgb(theme().outline).into() }
fn primary() -> Hsla { rgb(theme().accent).into() }
fn primary_container() -> Hsla { rgb(theme().accent_soft).into() }
fn sel_bg() -> Hsla { rgb(theme().sel_bg).into() }
fn sel_border() -> Hsla { rgb(theme().sel_border).into() }
fn sel_text() -> Hsla { rgb(theme().sel_text).into() }
fn folder_blue() -> Hsla { rgb(theme().folder).into() }
fn card() -> Hsla { rgb(theme().card).into() }
fn mono_text(text: String, size: f32, color: Hsla) -> Div {
    div().font_family("Roboto Mono").text_size(px(size)).text_color(color).child(text)
}

// ------------------------------------------------------------- animasi
// Paket halus: fade + geser kecil, ease-out kubik, durasi pendek.
// Kunci animasi = identitas konten; ganti kunci = animasi jalan lagi.
fn ease_out(t: f32) -> f32 { 1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3) }

fn anim_fade_slide(el: Div, key: String, ms: u64, dx: f32, dy: f32) -> AnyElement {
    el.with_animation(
        SharedString::from(key),
        Animation::new(std::time::Duration::from_millis(ms)).with_easing(ease_out),
        move |el, delta| {
            el.opacity(delta)
                .ml(px(dx * (1.0 - delta)))
                .mt(px(dy * (1.0 - delta)))
        },
    ).into_any_element()
}

const PALETTE_COMMANDS: &[(&str, &str)] = &[
    ("sidebar", "Tampilkan/Sembunyikan Sidebar (Ctrl+B)"),
    ("inspector", "Tampilkan/Sembunyikan Inspector (Ctrl+I)"),
    ("grid", "Tampilan Ikon"),
    ("list", "Tampilan Daftar"),
    ("hidden", "Tampilkan Berkas Tersembunyi (Ctrl+H)"),
    ("new-folder", "Folder Baru (Ctrl+Shift+N)"),
    ("new-tab", "Tab Baru (Ctrl+T)"),
    ("terminal", "Buka Terminal di Folder Ini"),
    ("home", "Ke Beranda"),
    ("downloads", "Ke Unduhan"),
    ("documents", "Ke Dokumen"),
    ("trash", "Ke Tempat Sampah"),
    ("bulk-rename", "Ganti Nama Massal"),
    ("quicklook", "Pratinjau Cepat (Space)"),
    ("properties", "Properti (Alt+Enter)"),
    ("compress-zip", "Kompres ke ZIP"),
    ("recursive", "Cari di Subfolder"),
    ("disk-analyzer", "Analisis Disk (DiskTree)"),
    ("ai", "Tanya AI tentang Berkas/Folder Ini"),
];

// ----------------------------------------------------------------- model
#[derive(Clone)]
struct Entry {
    name: String,
    path: PathBuf,
    is_dir: bool,
    is_symlink: bool,
    broken_link: bool,
    locked: bool,
    size: u64,
    modified: Option<SystemTime>,
    created: Option<SystemTime>,
    mode: u32,
    kind: &'static str,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum ViewMode { Grid, List }

fn kind_of(path: &Path, is_dir: bool) -> &'static str {
    if is_dir {
        return if path.file_name().map(|n| n.to_string_lossy().starts_with('.')).unwrap_or(false) {
            "Folder Tersembunyi"
        } else { "Folder" };
    }
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    match ext.as_str() {
        "png" | "jpg" | "jpeg" | "gif" | "webp" | "svg" | "bmp" | "ico" | "avif" => "Gambar",
        "mp4" | "mkv" | "webm" | "mov" | "avi" => "Video",
        "mp3" | "flac" | "ogg" | "wav" | "m4a" => "Audio",
        "zip" | "7z" | "rar" => "Arsip",
        "tar" | "gz" | "xz" | "zst" => "Arsip Tar",
        "rs" => "Kode Rust",
        "py" => "Skrip Python",
        "sh" => "Skrip Shell",
        "yml" | "yaml" => "Konfigurasi YAML",
        "toml" => "Konfigurasi TOML",
        "json" => "Dokumen JSON",
        "md" => "Dokumen Markdown",
        "pdf" => "Dokumen PDF",
        "doc" | "docx" | "odt" | "txt" | "rtf" => "Dokumen",
        "xls" | "xlsx" | "ods" | "csv" => "Spreadsheet",
        "ppt" | "pptx" | "odp" => "Presentasi",
        "js" | "ts" | "go" | "c" | "cpp" | "h" | "java" | "html" | "css" => "Kode",
        _ => "Berkas",
    }
}



fn category_of(entry: &Entry) -> &'static str {
    if entry.is_dir { return "Folder"; }
    match entry.kind {
        "Gambar" => "Gambar",
        "Video" => "Video",
        "Audio" => "Audio",
        "Arsip" | "Arsip Tar" => "Arsip",
        k if k.starts_with("Kode") || k.starts_with("Skrip") => "Kode",
        "Dokumen" | "Dokumen PDF" | "Dokumen Markdown" | "Dokumen JSON"
        | "Spreadsheet" | "Presentasi" => "Dokumen",
        _ => "Lainnya",
    }
}

fn entry_from_dir(item: &std::fs::DirEntry) -> Entry {
    let p = item.path();
    // file_type comes from the dirent itself (no stat); metadata() follows
    // symlinks with a single stat. Two stats per entry doubled load time.
    let is_symlink = item.file_type().map(|t| t.is_symlink()).unwrap_or(false);
    let md_result = item.metadata();
    let locked = matches!(&md_result, Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied);
    let md = md_result.ok();
    let broken_link = is_symlink && md.is_none() && !locked;
    let is_dir = md.as_ref().map(|m| m.is_dir()).unwrap_or(false);
    Entry {
        name: item.file_name().to_string_lossy().into_owned(),
        size: md.as_ref().map(|m| m.len()).unwrap_or(0),
        modified: md.as_ref().and_then(|m| m.modified().ok()),
        created: md.as_ref().and_then(|m| m.created().ok()),
        mode: md.as_ref().map(|m| mode_of(m)).unwrap_or(0),
        kind: kind_of(&p, is_dir),
        path: p,
        is_dir,
        is_symlink,
        broken_link,
        locked,
    }
}

fn load_dir(path: &Path) -> Result<Vec<Entry>, String> {
    let rd = std::fs::read_dir(path)
        .map_err(|e| format!("Tidak bisa membuka {}: {e}", path.display()))?;
    let items: Vec<std::fs::DirEntry> = rd.flatten().collect();
    // Metadata stats dominate on huge folders; fan them out past a few
    // thousand entries (100k files: ~300ms serial -> well under 100ms).
    if items.len() > 4000 {
        let threads = std::thread::available_parallelism()
            .map(|n| n.get()).unwrap_or(4).clamp(2, 8);
        let chunk = items.len().div_ceil(threads);
        let parts: Vec<Vec<Entry>> = std::thread::scope(|scope| {
            let handles: Vec<_> = items.chunks(chunk)
                .map(|c| scope.spawn(move || c.iter().map(entry_from_dir).collect::<Vec<_>>()))
                .collect();
            handles.into_iter().map(|h| h.join().unwrap_or_default()).collect()
        });
        let mut entries = Vec::with_capacity(items.len());
        for part in parts { entries.extend(part); }
        Ok(entries)
    } else {
        Ok(items.iter().map(entry_from_dir).collect())
    }
}

/// ASCII case-insensitive compare without allocating lowercase copies;
/// sort comparators run O(n log n) times on huge folders.
fn cmp_ci(a: &str, b: &str) -> std::cmp::Ordering {
    a.bytes().map(|c| c.to_ascii_lowercase())
        .cmp(b.bytes().map(|c| c.to_ascii_lowercase()))
}

/// Urutan alami: file2 < file10, case-insensitive.
fn cmp_natural(a: &str, b: &str) -> std::cmp::Ordering {
    use std::cmp::Ordering;
    let (ab, bb) = (a.as_bytes(), b.as_bytes());
    let (mut i, mut j) = (0, 0);
    while i < ab.len() && j < bb.len() {
        if ab[i].is_ascii_digit() && bb[j].is_ascii_digit() {
            let (mut na, mut nb) = (0u64, 0u64);
            while i < ab.len() && ab[i].is_ascii_digit() {
                na = na.saturating_mul(10).saturating_add((ab[i] - b'0') as u64);
                i += 1;
            }
            while j < bb.len() && bb[j].is_ascii_digit() {
                nb = nb.saturating_mul(10).saturating_add((bb[j] - b'0') as u64);
                j += 1;
            }
            match na.cmp(&nb) {
                Ordering::Equal => continue,
                other => return other,
            }
        }
        match ab[i].to_ascii_lowercase().cmp(&bb[j].to_ascii_lowercase()) {
            Ordering::Equal => { i += 1; j += 1; }
            other => return other,
        }
    }
    (ab.len() - i).cmp(&(bb.len() - j))
}

fn fmt_size(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut v = bytes as f64;
    let mut i = 0;
    while v >= 1000.0 && i < UNITS.len() - 1 { v /= 1000.0; i += 1; }
    if i == 0 { format!("{bytes} B") }
    else { format!("{:.1} {}", v, UNITS[i]).replace('.', ",") }
}

fn fmt_time(t: Option<SystemTime>) -> String {
    let Some(t) = t else { return "—".into() };
    let Ok(dur) = SystemTime::now().duration_since(t) else { return "—".into() };
    let secs = dur.as_secs();
    match secs {
        0..=3599 => "Hari ini".into(),
        3600..=86399 => format!("Hari ini, {} jam lalu", secs / 3600),
        86400..=172799 => "Kemarin".into(),
        86400..=2591999 => format!("{} hari lalu", secs / 86400),
        _ => format!("{} bln lalu", secs / 2592000),
    }
}

fn fmt_perm(mode: u32, is_dir: bool) -> String {
    let mut s = String::with_capacity(10);
    s.push(if is_dir { 'd' } else { '-' });
    for (bit, ch) in [
        (0o400, 'r'), (0o200, 'w'), (0o100, 'x'),
        (0o040, 'r'), (0o020, 'w'), (0o010, 'x'),
        (0o004, 'r'), (0o002, 'w'), (0o001, 'x'),
    ] {
        s.push(if mode & bit != 0 { ch } else { '-' });
    }
    s
}

fn home_dir() -> PathBuf {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(if cfg!(windows) { "C:\\" } else { "/" }))
}
fn owner_of(path: &std::path::Path) -> String {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if let Ok(m) = std::fs::symlink_metadata(path) {
            let lookup = |file: &str, id: u32| -> String {
                std::fs::read_to_string(file).ok()
                    .and_then(|t| t.lines().find_map(|l| {
                        let mut f = l.split(':');
                        let name = f.next()?;
                        let _ = f.next()?;
                        (f.next()?.parse::<u32>().ok()? == id).then(|| name.to_string())
                    }))
                    .unwrap_or_else(|| id.to_string())
            };
            return format!("{}:{}", lookup("/etc/passwd", m.uid()), lookup("/etc/group", m.gid()));
        }
    }
    format!("{0}:{0}", user_name())
}

fn user_name() -> String {
    std::env::var("USER")
        .or_else(|_| std::env::var("USERNAME"))
        .unwrap_or_else(|_| "user".into())
}

/// Direktori konfigurasi Neo per-OS.
fn neo_config_dir() -> PathBuf {
    #[cfg(windows)]
    {
        if let Some(appdata) = std::env::var_os("APPDATA") {
            return PathBuf::from(appdata).join("Neo");
        }
    }
    home_dir().join(".config/neo")
}

/// Direktori cache Neo per-OS.
fn neo_cache_dir() -> PathBuf {
    #[cfg(windows)]
    {
        if let Some(local) = std::env::var_os("LOCALAPPDATA") {
            return PathBuf::from(local).join("Neo/cache");
        }
    }
    home_dir().join(".cache")
}

fn mode_of(md: &std::fs::Metadata) -> u32 {
    #[cfg(unix)]
    {
        md.mode()
    }
    #[cfg(not(unix))]
    {
        let _ = md;
        0
    }
}

fn make_symlink(target: &Path, dst: &Path) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(target, dst)
    }
    #[cfg(windows)]
    {
        if target.is_dir() {
            std::os::windows::fs::symlink_dir(target, dst)
        } else {
            std::os::windows::fs::symlink_file(target, dst)
        }
    }
}

/// Buka berkas dengan aplikasi default OS.
fn open_with_default(path: &Path) {
    #[cfg(windows)]
    {
        let _ = std::process::Command::new("cmd")
            .args(["/C", "start", ""])
            .arg(path)
            .spawn();
    }
    #[cfg(not(windows))]
    {
        let _ = std::process::Command::new("xdg-open").arg(path).spawn();
    }
}

/// (total, used, avail) bytes for the filesystem holding `path`, via df.
fn disk_info(path: &Path) -> Option<(String, u64, u64, u64)> {
    #[cfg(windows)]
    {
        let drive = path.components().next()
            .map(|c| c.as_os_str().to_string_lossy().trim_end_matches([':', '\\']).to_string())
            .filter(|d| d.len() == 1)
            .unwrap_or_else(|| "C".into());
        let script = format!(
            "$d=Get-PSDrive -Name {drive} -PSProvider FileSystem; \"$($d.Used) $($d.Free)\""
        );
        let out = std::process::Command::new("powershell")
            .args(["-NoProfile", "-NonInteractive", "-Command", &script]).output().ok()?;
        let text = String::from_utf8_lossy(&out.stdout);
        let cols: Vec<&str> = text.split_whitespace().collect();
        if cols.len() < 2 { return None; }
        let used: u64 = cols[0].parse().ok()?;
        let avail: u64 = cols[1].parse().ok()?;
        return Some((format!("{drive}:"), used + avail, used, avail));
    }
    #[cfg(not(windows))]
    {
    let out = std::process::Command::new("df").arg("-kP").arg(path).output().ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    let line = text.lines().nth(1)?;
    let cols: Vec<&str> = line.split_whitespace().collect();
    if cols.len() < 4 { return None; }
    let total: u64 = cols[1].parse().ok()?;
    let used: u64 = cols[2].parse().ok()?;
    let avail: u64 = cols[3].parse().ok()?;
    Some((cols[0].to_string(), total * 1024, used * 1024, avail * 1024))
    }
}

/// (mount path, total, used, avail) untuk semua drive, satu panggilan OS.
fn all_disks(mounts: &[Mount]) -> Vec<(PathBuf, u64, u64, u64)> {
    #[cfg(windows)]
    {
        let _ = mounts;
        let script = "Get-PSDrive -PSProvider FileSystem | ForEach-Object { \"$($_.Name) $($_.Used) $($_.Free)\" }";
        if let Ok(out) = std::process::Command::new("powershell")
            .args(["-NoProfile", "-NonInteractive", "-Command", script]).output() {
            let text = String::from_utf8_lossy(&out.stdout);
            return text.lines().filter_map(|line| {
                let cols: Vec<&str> = line.split_whitespace().collect();
                if cols.len() < 3 { return None; }
                let used: u64 = cols[1].parse().ok()?;
                let avail: u64 = cols[2].parse().ok()?;
                Some((PathBuf::from(format!("{}:\\", cols[0])), used + avail, used, avail))
            }).collect();
        }
        return Vec::new();
    }
    #[cfg(not(windows))]
    {
        mounts.iter().filter_map(|m| {
            disk_info(&m.path).map(|(_, t, u, a)| (m.path.clone(), t, u, a))
        }).collect()
    }
}

fn open_terminal(dir: &Path) {
    #[cfg(windows)]
    {
        for term in ["wt", "powershell", "cmd"] {
            if std::process::Command::new(term).current_dir(dir).spawn().is_ok() {
                return;
            }
        }
        return;
    }
    #[cfg(not(windows))]
    for term in ["kitty", "alacritty", "foot", "wezterm", "ghostty", "konsole", "gnome-terminal", "xterm"] {
        let ok = std::process::Command::new(term)
            .current_dir(dir)
            .spawn()
            .is_ok();
        if ok { return; }
    }
}



// ------------------------------------------------------------------- thumbs
fn file_uri(path: &Path) -> String {
    let mut uri = String::from("file://");
    for b in path.as_os_str().as_encoded_bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'/' | b'-' | b'_' | b'.' | b'~' => {
                uri.push(*b as char)
            }
            _ => uri.push_str(&format!("%{b:02X}")),
        }
    }
    uri
}

fn thumb_cache_path(path: &Path) -> PathBuf {
    use md5::{Digest, Md5};
    let hash = format!("{:x}", Md5::digest(file_uri(path).as_bytes()));
    neo_cache_dir().join("thumbnails/large").join(format!("{hash}.png"))
}

fn is_image(entry: &Entry) -> bool { entry.kind == "Gambar" }
fn is_video(entry: &Entry) -> bool { entry.kind == "Video" }

fn generate_thumb(src: &Path, dst: &Path, video: bool) -> bool {
    if let Some(parent) = dst.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let tmp = dst.with_extension("tmp.png");
    let ok = if video {
        std::process::Command::new("ffmpegthumbnailer")
            .args(["-i"]).arg(src).args(["-o"]).arg(&tmp)
            .args(["-s", "256", "-t", "10%"])
            .stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null())
            .status().map(|st| st.success()).unwrap_or(false)
        || std::process::Command::new("ffmpeg")
            .args(["-y", "-ss", "1", "-i"]).arg(src)
            .args(["-frames:v", "1", "-vf", "scale=256:-1"]).arg(&tmp)
            .stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null())
            .status().map(|st| st.success()).unwrap_or(false)
    } else {
        std::process::Command::new("magick")
            .arg(src).args(["-auto-orient", "-thumbnail", "256x256"])
            .arg(&tmp)
            .stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null())
            .status().map(|st| st.success()).unwrap_or(false)
    };
    if ok && tmp.exists() {
        std::fs::rename(&tmp, dst).is_ok()
    } else {
        let _ = std::fs::remove_file(&tmp);
        false
    }
}


fn text_preview_n(path: &Path, max_lines: usize) -> Option<String> {
    use std::io::Read;
    let mut buf = vec![0u8; 16384];
    let mut file = std::fs::File::open(path).ok()?;
    let n = file.read(&mut buf).ok()?;
    buf.truncate(n);
    if buf.contains(&0) { return None; }
    let text = String::from_utf8_lossy(&buf);
    let lines: Vec<&str> = text.lines().take(max_lines).collect();
    if lines.is_empty() { return None; }
    Some(lines.join("\n"))
}

#[derive(Clone)]
struct DraggedFiles(Vec<(PathBuf, bool)>);

impl Render for DraggedFiles {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let label = if self.0.len() == 1 {
            self.0[0].0.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
        } else {
            format!("{} item", self.0.len())
        };
        div().flex().items_center().gap_2().px_3().py_2()
            .rounded(px(8.)).bg(surface()).border_1().border_color(outline()).shadow_lg()
            .opacity(0.92)
            .child(icon(IconName::Folder, 18., folder_blue()))
            .child(div().text_size(px(13.)).font_weight(FontWeight::MEDIUM)
                .text_color(on_surface()).child(label))
    }
}

// ------------------------------------------------------------------- ops
#[derive(Clone, Copy, PartialEq, Eq)]
enum ClipMode { Copy, Cut }

#[derive(Clone)]
enum UndoAction {
    /// (original, trashed) pairs
    Trash(Vec<(PathBuf, PathBuf)>),
    /// (from, to) pairs
    Move(Vec<(PathBuf, PathBuf)>),
    Rename(PathBuf, PathBuf),
}

fn unique_dest(dir: &Path, name: &str) -> PathBuf {
    let candidate = dir.join(name);
    if !candidate.exists() { return candidate; }
    let path = Path::new(name);
    let stem = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| name.into());
    let ext = path.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default();
    let mut n = 2;
    loop {
        let c = dir.join(format!("{stem} salinan {n}{ext}"));
        if !c.exists() { return c; }
        n += 1;
    }
}

fn copy_recursive(src: &Path, dst: &Path) -> std::io::Result<()> {
    let md = std::fs::symlink_metadata(src)?;
    if md.file_type().is_symlink() {
        let target = std::fs::read_link(src)?;
        make_symlink(&target, dst)?;
    } else if md.is_dir() {
        std::fs::create_dir_all(dst)?;
        for item in std::fs::read_dir(src)?.flatten() {
            copy_recursive(&item.path(), &dst.join(item.file_name()))?;
        }
    } else {
        std::fs::copy(src, dst)?;
    }
    Ok(())
}

fn move_path(src: &Path, dst: &Path) -> std::io::Result<()> {
    match std::fs::rename(src, dst) {
        Ok(()) => Ok(()),
        Err(_) => {
            copy_recursive(src, dst)?;
            if src.is_dir() && !src.is_symlink() {
                std::fs::remove_dir_all(src)
            } else {
                std::fs::remove_file(src)
            }
        }
    }
}

fn trash_dir() -> PathBuf {
    #[cfg(windows)]
    {
        PathBuf::from("C:\\$Recycle.Bin")
    }
    #[cfg(not(windows))]
    {
        home_dir().join(".local/share/Trash")
    }
}

fn trash_files_dir() -> PathBuf {
    #[cfg(windows)]
    {
        trash_dir()
    }
    #[cfg(not(windows))]
    {
        trash_dir().join("files")
    }
}

fn chrono_now() -> String {
    let out = if cfg!(windows) {
        std::process::Command::new("powershell")
            .args(["-NoProfile", "-Command", "Get-Date -Format yyyy-MM-ddTHH:mm:ss"])
            .output()
    } else {
        std::process::Command::new("date").arg("+%Y-%m-%dT%H:%M:%S").output()
    };
    out.map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|_| "2026-01-01T00:00:00".into())
}

fn delete_recursive(path: &Path) -> std::io::Result<()> {
    if path.is_dir() && !path.is_symlink() {
        std::fs::remove_dir_all(path)
    } else {
        std::fs::remove_file(path)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum MenuAction {
    Open, OpenTerminal, Copy, Cut, Paste, Rename, Trash, DeleteForever,
    CopyPath, NewFolder, Refresh, SelectAll, OpenNewTab, AddBookmark,
    CompressZip, CompressTarGz, Compress7z, CompressZst, Extract, OpenWith, Properties,
    OpenBrowser(usize), CopyUri, CopyName, Duplicate, MakeSymlink,
    BulkRename, RestoreTrash, EmptyTrash, Checksum, QuickLook,
    DiskAnalyzer, AiAsk,
}


// ------------------------------------------------------------------- tabs/bookmarks/mounts
#[derive(Clone)]
struct TabSnapshot {
    cwd: PathBuf,
    history: Vec<PathBuf>,
    history_ix: usize,
    view: ViewMode,
    show_hidden: bool,
    selected: HashSet<PathBuf>,
    sort: SortMode,
    sort_desc: bool,
}

fn bookmarks_file() -> PathBuf {
    neo_config_dir().join("bookmarks.txt")
}

fn load_bookmarks() -> Vec<PathBuf> {
    let file = bookmarks_file();
    if let Ok(text) = std::fs::read_to_string(&file) {
        return text.lines().map(|l| PathBuf::from(l.trim()))
            .filter(|p| p.is_dir()).collect();
    }
    // first run: import GTK bookmarks if present
    let gtk = home_dir().join(".config/gtk-3.0/bookmarks");
    if let Ok(text) = std::fs::read_to_string(gtk) {
        let paths: Vec<PathBuf> = text.lines()
            .filter_map(|l| l.split_whitespace().next())
            .filter_map(|u| u.strip_prefix("file://"))
            .map(|p| PathBuf::from(percent_decode(p)))
            .filter(|p| p.is_dir())
            .collect();
        if !paths.is_empty() {
            save_bookmarks(&paths);
            return paths;
        }
    }
    Vec::new()
}

fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn save_bookmarks(paths: &[PathBuf]) {
    let file = bookmarks_file();
    if let Some(parent) = file.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let text = paths.iter().map(|p| p.display().to_string()).collect::<Vec<_>>().join("\n");
    let _ = std::fs::write(file, text);
}

#[derive(Clone)]
struct Mount {
    label: String,
    path: PathBuf,
    removable: bool,
}

fn list_mounts() -> Vec<Mount> {
    let mut mounts = Vec::new();
    #[cfg(windows)]
    {
        for letter in b'A'..=b'Z' {
            let root = PathBuf::from(format!("{}:\\", letter as char));
            if root.is_dir() {
                mounts.push(Mount {
                    label: format!("Drive {}:", letter as char),
                    path: root,
                    removable: false,
                });
            }
        }
        return mounts;
    }
    #[cfg(not(windows))]
    {
    let Ok(text) = std::fs::read_to_string("/proc/mounts") else { return mounts };
    for line in text.lines() {
        let cols: Vec<&str> = line.split_whitespace().collect();
        if cols.len() < 3 { continue; }
        let (dev, mount, fstype) = (cols[0], cols[1].replace("\\040", " "), cols[2]);
        if !matches!(fstype, "ext4" | "btrfs" | "xfs" | "vfat" | "exfat" | "ntfs3" | "ntfs" | "fuse.sshfs" | "nfs" | "nfs4" | "cifs") {
            continue;
        }
        let path = PathBuf::from(&mount);
        let interesting = mount == "/" || mount == "/home"
            || mount.starts_with("/mnt/") || mount.starts_with("/media/")
            || mount.starts_with("/run/media/");
        if !interesting || !path.is_dir() { continue; }
        if mounts.iter().any(|m: &Mount| m.path == path) { continue; }
        let removable = mount.starts_with("/run/media/") || mount.starts_with("/media/");
        let label = if mount == "/home" {
            "Home".to_string()
        } else if mount == "/" {
            "Sistem".to_string()
        } else {
            path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| mount.clone())
        };
        mounts.push(Mount { label, path, removable });
    }
    mounts.sort_by(|a, b| a.path.cmp(&b.path));
    }
    mounts
}


// ------------------------------------------------------------------- archive/openwith/props
fn is_archive(path: &Path) -> bool {
    let name = path.file_name().map(|n| n.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
    [".zip", ".tar", ".tar.gz", ".tgz", ".tar.xz", ".txz", ".tar.bz2", ".tbz2",
     ".tar.zst", ".tzst", ".tar.lz4", ".tar.lzma", ".tar.br", ".7z", ".rar",
     ".gz", ".xz", ".bz2", ".zst", ".lz4", ".lzma", ".br", ".cab", ".iso",
     ".dmg", ".deb", ".rpm", ".apk", ".jar", ".war", ".ear", ".cbz", ".cbr",
     ".epub", ".docx", ".xlsx", ".pptx", ".odt", ".ods", ".odp", ".z", ".lz",
     ".lzh", ".arj", ".ace", ".zoo", ".cpio", ".shar", ".wim", ".swm", ".esd",
     ".vhd", ".vhdx", ".vmdk", ".qcow2", ".img", ".001"]
        .iter().any(|ext| name.ends_with(ext))
}

fn archive_stem(path: &Path) -> String {
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    for ext in [".tar.gz", ".tar.xz", ".tar.bz2", ".tar.zst", ".tar.lz4", ".tar.lzma",
                ".tar.br", ".tgz", ".txz", ".tbz2", ".tzst", ".zip", ".tar", ".7z",
                ".rar", ".gz", ".xz", ".bz2", ".zst", ".lz4", ".lzma", ".br", ".cab",
                ".iso", ".dmg", ".deb", ".rpm", ".apk", ".jar", ".cbz", ".cbr",
                ".epub", ".cpio", ".wim", ".img"] {
        if name.to_ascii_lowercase().ends_with(ext) {
            return name[..name.len() - ext.len()].to_string();
        }
    }
    name
}

#[derive(Clone)]
struct DesktopApp {
    name: String,
    exec: String,
    desktop_file: String,
    is_default: bool,
}

fn mime_of(path: &Path) -> String {
    std::process::Command::new("xdg-mime")
        .args(["query", "filetype"]).arg(path)
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default()
}

fn apps_for_mime(mime: &str) -> Vec<DesktopApp> {
    let default = std::process::Command::new("xdg-mime")
        .args(["query", "default", mime])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default();
    let mut apps = Vec::new();
    let mut seen = HashSet::new();
    let dirs = [
        home_dir().join(".local/share/applications"),
        PathBuf::from("/usr/share/applications"),
        PathBuf::from("/var/lib/flatpak/exports/share/applications"),
    ];
    for dir in dirs {
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().map(|e| e != "desktop").unwrap_or(true) { continue; }
            let file_name = entry.file_name().to_string_lossy().into_owned();
            if !seen.insert(file_name.clone()) { continue; }
            let Ok(text) = std::fs::read_to_string(&path) else { continue };
            let mut name = String::new();
            let mut exec = String::new();
            let mut mimes = String::new();
            let mut nodisplay = false;
            let mut in_entry = false;
            for line in text.lines() {
                if line.starts_with('[') {
                    in_entry = line == "[Desktop Entry]";
                    continue;
                }
                if !in_entry { continue; }
                if let Some(v) = line.strip_prefix("Name=") { if name.is_empty() { name = v.into(); } }
                if let Some(v) = line.strip_prefix("Exec=") { exec = v.into(); }
                if let Some(v) = line.strip_prefix("MimeType=") { mimes = v.into(); }
                if line == "NoDisplay=true" { nodisplay = true; }
            }
            if nodisplay || name.is_empty() || exec.is_empty() { continue; }
            if mimes.split(';').any(|m| m == mime) {
                apps.push(DesktopApp {
                    name,
                    exec,
                    is_default: file_name == default,
                    desktop_file: file_name,
                });
            }
        }
    }
    apps.sort_by(|a, b| b.is_default.cmp(&a.is_default).then(a.name.cmp(&b.name)));
    apps
}

fn launch_app(exec: &str, path: &Path) {
    // expand field codes: %f/%F/%u/%U -> path, drop others
    let mut args: Vec<String> = Vec::new();
    let mut replaced = false;
    for token in exec.split_whitespace() {
        match token {
            "%f" | "%F" | "%u" | "%U" => {
                args.push(path.display().to_string());
                replaced = true;
            }
            t if t.starts_with('%') => {}
            t => args.push(t.trim_matches('"').to_string()),
        }
    }
    if args.is_empty() { return; }
    if !replaced { args.push(path.display().to_string()); }
    let _ = std::process::Command::new(&args[0])
        .args(&args[1..])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn();
}

fn dir_size(path: &Path) -> (u64, usize) {
    let mut total = 0u64;
    let mut count = 0usize;
    let mut stack = vec![path.to_path_buf()];
    while let Some(dir) = stack.pop() {
        if let Ok(entries) = std::fs::read_dir(&dir) {
            for entry in entries.flatten() {
                count += 1;
                if let Ok(md) = entry.metadata() {
                    if md.is_dir() {
                        stack.push(entry.path());
                    } else {
                        total += md.len();
                    }
                }
            }
        }
    }
    (total, count)
}


/// Semua browser terpasang: .desktop dengan handler http/https atau
/// kategori WebBrowser (Brave, Firefox, Chromium, Zen, dst).
fn detect_browsers() -> Vec<DesktopApp> {
    #[cfg(windows)]
    {
        let candidates = [
            ("Brave", "BraveSoftware/Brave-Browser/Application/brave.exe"),
            ("Google Chrome", "Google/Chrome/Application/chrome.exe"),
            ("Microsoft Edge", "Microsoft/Edge/Application/msedge.exe"),
            ("Mozilla Firefox", "Mozilla Firefox/firefox.exe"),
            ("Opera", "Opera/opera.exe"),
            ("Vivaldi", "Vivaldi/Application/vivaldi.exe"),
        ];
        let mut apps = Vec::new();
        for base in ["ProgramFiles", "ProgramFiles(x86)", "LOCALAPPDATA"] {
            if let Some(dir) = std::env::var_os(base) {
                for (name, rel) in candidates {
                    let exe = PathBuf::from(&dir).join(rel);
                    if exe.exists()
                        && !apps.iter().any(|a: &DesktopApp| a.name == name) {
                        apps.push(DesktopApp {
                            name: name.into(),
                            exec: exe.display().to_string(),
                            desktop_file: String::new(),
                            is_default: name == "Brave",
                        });
                    }
                }
            }
        }
        return apps;
    }
    #[cfg(not(windows))]
    {
    let mut apps = apps_for_mime("x-scheme-handler/http");
    for app in apps_for_mime("x-scheme-handler/https") {
        if !apps.iter().any(|a| a.desktop_file == app.desktop_file) {
            apps.push(app);
        }
    }
    apps.sort_by(|a, b| b.is_default.cmp(&a.is_default).then(a.name.cmp(&b.name)));
    apps
    }
}

fn launch_exec(exec: &str, arg: &str) {
    let mut parts: Vec<String> = Vec::new();
    let mut replaced = false;
    for tok in exec.split_whitespace() {
        if ["%u", "%U", "%f", "%F"].contains(&tok) {
            parts.push(arg.to_string());
            replaced = true;
        } else if !tok.starts_with('%') {
            parts.push(tok.trim_matches('"').to_string());
        }
    }
    if !replaced { parts.push(arg.to_string()); }
    if let Some((bin, args)) = parts.split_first() {
        let _ = std::process::Command::new(bin).args(args).spawn();
    }
}

fn ai_config_file() -> PathBuf { neo_config_dir().join("ai.txt") }

/// (api_key, base_url, model) dari ai.txt baris key=/base=/model=.
fn load_ai_config() -> (String, String, String) {
    let mut key = String::new();
    let mut base = "https://api.openai.com/v1".to_string();
    let mut model = "gpt-4o-mini".to_string();
    if let Ok(text) = std::fs::read_to_string(ai_config_file()) {
        for line in text.lines() {
            if let Some((k, v)) = line.split_once('=') {
                match k.trim() {
                    "key" => key = v.trim().to_string(),
                    "base" if !v.trim().is_empty() => base = v.trim().trim_end_matches('/').to_string(),
                    "model" if !v.trim().is_empty() => model = v.trim().to_string(),
                    _ => {}
                }
            }
        }
    }
    (key, base, model)
}

fn save_ai_key(key: &str) {
    let (_, base, model) = load_ai_config();
    if let Some(parent) = ai_config_file().parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _ = std::fs::write(ai_config_file(),
        format!("key={}\nbase={base}\nmodel={model}\n", key.trim()));
}

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

/// Panggil endpoint OpenAI-compatible via curl (tanpa dependensi baru).
fn ai_ask(prompt: &str) -> Result<String, String> {
    let (key, base, model) = load_ai_config();
    if key.is_empty() {
        return Err("API key AI belum diisi. Buka Pengaturan > AI, tempel API key kamu (OpenAI-compatible), lalu Simpan.".into());
    }
    let body = format!(
        "{{\"model\":\"{}\",\"messages\":[{{\"role\":\"system\",\"content\":\"Kamu asisten file manager Neo. Jawab ringkas dalam Bahasa Indonesia.\"}},{{\"role\":\"user\",\"content\":\"{}\"}}]}}",
        json_escape(&model), json_escape(prompt));
    let out = std::process::Command::new("curl")
        .args(["-sS", "--max-time", "60", "-X", "POST",
               &format!("{base}/chat/completions"),
               "-H", &format!("Authorization: Bearer {key}"),
               "-H", "Content-Type: application/json",
               "-d", &body])
        .output().map_err(|e| format!("curl gagal dijalankan: {e}"))?;
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    // ekstrak "content":"..." pertama tanpa parser JSON
    if let Some(pos) = text.find("\"content\"") {
        if let Some(start) = text[pos..].find("\":\"").map(|i| pos + i + 3) {
            let mut result = String::new();
            let mut chars = text[start..].chars();
            while let Some(c) = chars.next() {
                match c {
                    '\\' => match chars.next() {
                        Some('n') => result.push('\n'),
                        Some('t') => result.push('\t'),
                        Some('r') => {}
                        Some(other) => result.push(other),
                        None => break,
                    },
                    '"' => return Ok(result),
                    c => result.push(c),
                }
            }
            if !result.is_empty() { return Ok(result); }
        }
    }
    Err(format!("Respons AI tidak terbaca: {}", &text[..text.len().min(300)]))
}

/// Scan anak folder untuk Disk Analyzer: (path, bytes, is_dir) terurut besar.
fn scan_disk_tree(root: &Path) -> Vec<(PathBuf, u64, bool)> {
    let mut rows: Vec<(PathBuf, u64, bool)> = Vec::new();
    if let Ok(rd) = std::fs::read_dir(root) {
        for item in rd.flatten() {
            let path = item.path();
            let is_dir = item.file_type().map(|t| t.is_dir()).unwrap_or(false);
            let bytes = if is_dir {
                dir_size(&path).0
            } else {
                item.metadata().map(|m| m.len()).unwrap_or(0)
            };
            rows.push((path, bytes, is_dir));
        }
    }
    rows.sort_by(|a, b| b.1.cmp(&a.1));
    rows.truncate(40);
    rows
}

fn settings_file() -> PathBuf { neo_config_dir().join("settings.txt") }

fn load_settings() -> HashMap<String, String> {
    let mut map = HashMap::new();
    if let Ok(text) = std::fs::read_to_string(settings_file()) {
        for line in text.lines() {
            if let Some((k, v)) = line.split_once('=') {
                map.insert(k.trim().to_string(), v.trim().to_string());
            }
        }
    }
    map
}

// ------------------------------------------------------------------- sort/recent/search
#[derive(Clone, Copy, PartialEq, Eq)]
enum SortMode { Name, Date, Created, Size, Kind, Extension }

impl SortMode {
    fn label(self) -> &'static str {
        match self {
            SortMode::Name => "Nama",
            SortMode::Date => "Tanggal Diubah",
            SortMode::Size => "Ukuran",
            SortMode::Kind => "Jenis",
            SortMode::Created => "Tanggal Dibuat",
            SortMode::Extension => "Ekstensi",
        }
    }
}

fn entry_of(path: PathBuf) -> Option<Entry> {
    let is_symlink = std::fs::symlink_metadata(&path)
        .map(|m| m.file_type().is_symlink()).unwrap_or(false);
    let md = std::fs::metadata(&path).ok()?;
    let is_dir = md.is_dir();
    Some(Entry {
        name: path.file_name().map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| path.display().to_string()),
        size: md.len(),
        modified: md.modified().ok(),
        created: md.created().ok(),
        mode: mode_of(&md),
        kind: kind_of(&path, is_dir),
        path,
        is_dir,
        is_symlink,
        broken_link: false,
        locked: false,
    })
}

fn recent_entries() -> Vec<Entry> {
    let file = home_dir().join(".local/share/recently-used.xbel");
    let Ok(text) = std::fs::read_to_string(file) else { return Vec::new() };
    let mut items: Vec<(String, PathBuf)> = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if !line.starts_with("<bookmark href=\"file://") { continue; }
        let Some(href) = line.split('"').nth(1) else { continue };
        let Some(raw) = href.strip_prefix("file://") else { continue };
        let visited = line.split("visited=\"").nth(1)
            .and_then(|v| v.split('"').next()).unwrap_or("").to_string();
        items.push((visited, PathBuf::from(percent_decode(raw))));
    }
    items.sort_by(|a, b| b.0.cmp(&a.0));
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for (_, path) in items {
        if !seen.insert(path.clone()) { continue; }
        if let Some(entry) = entry_of(path) {
            out.push(entry);
            if out.len() >= 100 { break; }
        }
    }
    out
}

fn record_recent(path: &Path) {
    // best-effort: prepend a bookmark entry to recently-used.xbel
    let file = home_dir().join(".local/share/recently-used.xbel");
    let now = std::process::Command::new("date")
        .args(["-u", "+%Y-%m-%dT%H:%M:%SZ"])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|_| "2026-01-01T00:00:00Z".into());
    let href = file_uri(path);
    let entry = format!(
        "  <bookmark href=\"{href}\" added=\"{now}\" modified=\"{now}\" visited=\"{now}\">\n    <info><metadata owner=\"http://freedesktop.org\"><bookmark:applications><bookmark:application name=\"neo\" exec=\"neo %u\" modified=\"{now}\" count=\"1\"/></bookmark:applications></metadata></info>\n  </bookmark>\n"
    );
    let existing = std::fs::read_to_string(&file).unwrap_or_else(|_| {
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<xbel version=\"1.0\"\n      xmlns:bookmark=\"http://www.freedesktop.org/standards/desktop-bookmarks\"\n      xmlns:mime=\"http://www.freedesktop.org/standards/shared-mime-info\"\n>\n</xbel>\n".into()
    });
    // remove previous entries for same href (simple line filter on bookmark start)
    let mut cleaned = String::new();
    let mut skip = false;
    for line in existing.lines() {
        if line.contains("<bookmark href=") {
            skip = line.contains(&format!("href=\"{href}\""));
        }
        if skip {
            if line.contains("</bookmark>") { skip = false; }
            continue;
        }
        cleaned.push_str(line);
        cleaned.push('\n');
    }
    let updated = if let Some(pos) = cleaned.rfind("</xbel>") {
        format!("{}{}{}", &cleaned[..pos], entry, &cleaned[pos..])
    } else {
        format!("{cleaned}{entry}</xbel>\n")
    };
    let _ = std::fs::write(&file, updated);
}

fn recursive_search(root: &Path, query: &str, show_hidden: bool) -> Vec<Entry> {
    use std::sync::Mutex as StdMutex;
    let q = query.to_ascii_lowercase();
    let skip = [".git", "target", "node_modules", ".cache", "__pycache__"];
    let queue = StdMutex::new(vec![root.to_path_buf()]);
    let active = std::sync::atomic::AtomicUsize::new(0);
    let results = StdMutex::new(Vec::new());
    let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4).min(8);
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| loop {
                let dir = {
                    let mut q = queue.lock().unwrap();
                    q.pop()
                };
                let Some(dir) = dir else {
                    if active.load(std::sync::atomic::Ordering::Relaxed) == 0 { break; }
                    std::thread::sleep(std::time::Duration::from_millis(2));
                    continue;
                };
                active.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                if results.lock().unwrap().len() < 500 {
                    if let Ok(entries) = std::fs::read_dir(&dir) {
                        let mut subdirs = Vec::new();
                        for item in entries.flatten() {
                            let path = item.path();
                            let name = item.file_name().to_string_lossy().into_owned();
                            if !show_hidden && name.starts_with('.') { continue; }
                            let is_dir = item.file_type().map(|t| t.is_dir()).unwrap_or(false);
                            if name.to_ascii_lowercase().contains(&q) {
                                if let Some(entry) = entry_of(path.clone()) {
                                    let mut r = results.lock().unwrap();
                                    if r.len() < 500 { r.push(entry); }
                                }
                            }
                            if is_dir && !skip.contains(&name.as_str()) {
                                subdirs.push(path);
                            }
                        }
                        if !subdirs.is_empty() {
                            queue.lock().unwrap().extend(subdirs);
                        }
                    }
                }
                active.fetch_sub(1, std::sync::atomic::Ordering::Relaxed);
            });
        }
    });
    let mut out = results.into_inner().unwrap();
    out.sort_by(|a, b| cmp_ci(&a.name, &b.name));
    out
}

// ------------------------------------------------------------------- async jobs
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};

struct JobShared {
    done: AtomicU64,
    total: AtomicU64,
    cancel: AtomicBool,
    finished: AtomicBool,
    label: Mutex<String>,
    bytes: bool,
}

impl JobShared {
    fn new(label: String, bytes: bool) -> Arc<Self> {
        Arc::new(Self {
            done: AtomicU64::new(0),
            total: AtomicU64::new(0),
            cancel: AtomicBool::new(false),
            finished: AtomicBool::new(false),
            label: Mutex::new(label),
            bytes,
        })
    }
    fn cancelled(&self) -> bool { self.cancel.load(Ordering::Relaxed) }
    fn add_done(&self, n: u64) { self.done.fetch_add(n, Ordering::Relaxed); }
    fn set_label(&self, label: String) {
        if let Ok(mut l) = self.label.lock() { *l = label; }
    }
}

struct JobOutcome {
    message: String,
    undo: Option<UndoAction>,
    clear_clipboard: bool,
}

fn total_size(paths: &[PathBuf]) -> u64 {
    paths.iter().map(|p| {
        if p.is_dir() && !p.is_symlink() { dir_size(p).0 }
        else { std::fs::metadata(p).map(|m| m.len()).unwrap_or(0) }
    }).sum()
}

fn copy_file_progress(src: &Path, dst: &Path, job: &JobShared) -> std::io::Result<()> {
    use std::io::{Read, Write};
    #[cfg(unix)]
    let same_dev = match (std::fs::metadata(src), std::fs::metadata(dst.parent().unwrap_or(dst))) {
        (Ok(a), Ok(b)) => a.dev() == b.dev(),
        _ => false,
    };
    #[cfg(not(unix))]
    let same_dev = src.components().next() == dst.components().next();
    if same_dev {
        // copy_file_range / reflink on btrfs: near-instant, benchmarked
        let n = std::fs::copy(src, dst)?;
        job.add_done(n);
        return Ok(());
    }
    let mut input = std::fs::File::open(src)?;
    let mut output = std::fs::File::create(dst)?;
    let mut buf = vec![0u8; 1024 * 1024];
    loop {
        if job.cancelled() {
            drop(output);
            let _ = std::fs::remove_file(dst);
            return Err(std::io::Error::new(std::io::ErrorKind::Interrupted, "dibatalkan"));
        }
        let n = input.read(&mut buf)?;
        if n == 0 { break; }
        output.write_all(&buf[..n])?;
        job.add_done(n as u64);
    }
    if let Ok(md) = std::fs::metadata(src) {
        let _ = std::fs::set_permissions(dst, md.permissions());
    }
    Ok(())
}

fn copy_recursive_progress(src: &Path, dst: &Path, job: &JobShared) -> std::io::Result<()> {
    if job.cancelled() {
        return Err(std::io::Error::new(std::io::ErrorKind::Interrupted, "dibatalkan"));
    }
    let md = std::fs::symlink_metadata(src)?;
    if md.file_type().is_symlink() {
        let target = std::fs::read_link(src)?;
        make_symlink(&target, dst)?;
    } else if md.is_dir() {
        std::fs::create_dir_all(dst)?;
        for item in std::fs::read_dir(src)?.flatten() {
            copy_recursive_progress(&item.path(), &dst.join(item.file_name()), job)?;
        }
    } else {
        job.set_label(format!("Menyalin {}",
            src.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()));
        copy_file_progress(src, dst, job)?;
    }
    Ok(())
}

fn move_path_progress(src: &Path, dst: &Path, job: &JobShared) -> std::io::Result<()> {
    match std::fs::rename(src, dst) {
        Ok(()) => {
            job.add_done(total_size(&[dst.to_path_buf()]));
            Ok(())
        }
        Err(_) => {
            copy_recursive_progress(src, dst, job)?;
            if src.is_dir() && !src.is_symlink() {
                std::fs::remove_dir_all(src)
            } else {
                std::fs::remove_file(src)
            }
        }
    }
}

fn trash_one_progress(path: &Path, job: &JobShared) -> std::io::Result<PathBuf> {
    #[cfg(windows)]
    {
        // Recycle Bin asli Windows via VisualBasic FileIO.
        let script = format!(
            "Add-Type -AssemblyName Microsoft.VisualBasic; \
             [Microsoft.VisualBasic.FileIO.FileSystem]::Delete{}('{}', 'OnlyErrorDialogs', 'SendToRecycleBin')",
            if path.is_dir() { "Directory" } else { "File" },
            path.display().to_string().replace('\'', "''"),
        );
        let out = std::process::Command::new("powershell")
            .args(["-NoProfile", "-Command", &script]).output()?;
        if out.status.success() && !path.exists() {
            job.add_done(total_size(&[path.to_path_buf()]));
            return Ok(trash_dir());
        }
        return Err(std::io::Error::new(std::io::ErrorKind::Other,
            "gagal memindah ke Recycle Bin"));
    }
    #[cfg(not(windows))]
    {
    let files = trash_dir().join("files");
    let info = trash_dir().join("info");
    std::fs::create_dir_all(&files)?;
    std::fs::create_dir_all(&info)?;
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "berkas".into());
    let dest = unique_dest(&files, &name);
    let dest_name = dest.file_name().unwrap().to_string_lossy().into_owned();
    let info_text = format!("[Trash Info]\nPath={}\nDeletionDate={}\n", path.display(), chrono_now());
    std::fs::write(info.join(format!("{dest_name}.trashinfo")), info_text)?;
    move_path_progress(path, &dest, job)?;
    Ok(dest)
    }
}




fn smart_label(name: &str, max_chars: usize) -> String {
    let max_chars = max_chars.max(8);
    if name.chars().count() <= max_chars { return name.to_string(); }
    // Preserve a short extension; ellipsis only at the end of line 2,
    // never middle-truncation that hides the meaningful middle of a name.
    let (stem, ext) = match name.rsplit_once('.') {
        Some((stem, ext)) if !stem.is_empty() && (1..=6).contains(&ext.chars().count())
            && !ext.contains(char::is_whitespace) => (stem, format!(".{ext}")),
        _ => (name, String::new()),
    };
    let chars: Vec<char> = stem.chars().collect();
    if chars.len() <= max_chars {
        // Stem fits one line but stem+ext does not: wrap ext to line 2 if needed.
        if chars.len() + ext.chars().count() <= max_chars { return name.to_string(); }
        let keep = max_chars.saturating_sub(ext.chars().count() + 1);
        let head: String = chars.iter().take(keep).collect();
        return format!("{}\n{}…{}", head.trim_end_matches([' ', '-', '_']), "", ext)
            .replace("\n…", "\n…");
    }
    // First line: break at the last separator that still fills the line
    // reasonably; hard-break only for a single very long token.
    let lo = (max_chars as f32 * 0.55) as usize;
    let mut brk = max_chars;
    for i in (lo..=max_chars.min(chars.len() - 1)).rev() {
        if matches!(chars[i - 1], ' ' | '-' | '_' | '.') { brk = i; break; }
    }
    let first: String = chars[..brk].iter().collect();
    let first = first.trim_end_matches([' ', '-', '_']).to_string();
    let rest: String = chars[brk..].iter().collect();
    let rest = rest.trim_start_matches([' ', '-', '_']).to_string();
    let rest_chars: Vec<char> = rest.chars().collect();
    if rest_chars.len() + ext.chars().count() <= max_chars {
        return format!("{first}\n{rest}{ext}");
    }
    let keep = max_chars.saturating_sub(ext.chars().count() + 1);
    let head: String = rest_chars.iter().take(keep).collect();
    format!("{first}\n{}…{}", head.trim_end_matches([' ', '-', '_']), ext.trim_start_matches('.'))
}

fn tags_file() -> PathBuf { neo_config_dir().join("tags.txt") }

fn load_tags() -> HashMap<PathBuf, String> {
    let mut map = HashMap::new();
    if let Ok(text) = std::fs::read_to_string(tags_file()) {
        for line in text.lines() {
            if let Some((tag, path)) = line.split_once('\t') {
                map.insert(PathBuf::from(path), tag.to_string());
            }
        }
    }
    map
}

fn save_tags(tags: &HashMap<PathBuf, String>) {
    if let Some(parent) = tags_file().parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let text: Vec<String> = tags.iter()
        .map(|(path, tag)| format!("{tag}\t{}", path.display()))
        .collect();
    let _ = std::fs::write(tags_file(), text.join("\n"));
}


// ------------------------------------------------------- single instance
const NEO_INSTANCE_ADDR: &str = "127.0.0.1:47821";

/// If another Neo is running, ask it to open `path` and return true.
fn forward_to_running(path: &Path) -> bool {
    use std::io::Write;
    if let Ok(mut stream) = std::net::TcpStream::connect(NEO_INSTANCE_ADDR) {
        let _ = writeln!(stream, "{}", path.display());
        return true;
    }
    false
}

fn spawn_instance_server() -> mpsc::Receiver<PathBuf> {
    use std::io::{BufRead, BufReader};
    let (tx, rx) = mpsc::channel();
    if let Ok(listener) = std::net::TcpListener::bind(NEO_INSTANCE_ADDR) {
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(stream) = stream else { continue };
                let tx = tx.clone();
                std::thread::spawn(move || {
                    let mut line = String::new();
                    if BufReader::new(stream).read_line(&mut line).is_ok() {
                        let path = PathBuf::from(line.trim());
                        if path.is_dir() {
                            let _ = tx.send(path);
                        }
                    }
                });
            }
        });
    }
    rx
}

// ------------------------------------------------------------ file watcher
#[cfg(not(unix))]
fn spawn_watcher(watched: Arc<Mutex<PathBuf>>) -> mpsc::Receiver<()> {
    // Windows: polling snapshot nama+ukuran+mtime folder aktif.
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let snapshot = |dir: &Path| -> Vec<(String, u64)> {
            let mut out: Vec<(String, u64)> = std::fs::read_dir(dir)
                .map(|rd| rd.flatten().map(|e| {
                    let size = e.metadata().map(|m| m.len()).unwrap_or(0);
                    (e.file_name().to_string_lossy().into_owned(), size)
                }).collect())
                .unwrap_or_default();
            out.sort();
            out
        };
        let mut last_dir = PathBuf::new();
        let mut last = Vec::new();
        loop {
            std::thread::sleep(std::time::Duration::from_millis(700));
            let dir = watched.lock().unwrap().clone();
            let now = snapshot(&dir);
            if dir == last_dir && now != last && tx.send(()).is_err() {
                return;
            }
            last_dir = dir;
            last = now;
        }
    });
    rx
}

#[cfg(unix)]
fn spawn_watcher(watched: Arc<Mutex<PathBuf>>) -> mpsc::Receiver<()> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || unsafe {
        let fd = libc::inotify_init1(libc::IN_CLOEXEC | libc::IN_NONBLOCK);
        if fd < 0 { return; }
        let mut current = PathBuf::new();
        let mut wd = -1;
        loop {
            let want = watched.lock().unwrap().clone();
            if want != current {
                if wd >= 0 { libc::inotify_rm_watch(fd, wd); }
                let cpath = match std::ffi::CString::new(want.as_os_str().as_encoded_bytes()) {
                    Ok(c) => c,
                    Err(_) => { current = want; wd = -1; continue; }
                };
                wd = libc::inotify_add_watch(
                    fd, cpath.as_ptr(),
                    libc::IN_CREATE | libc::IN_DELETE | libc::IN_MOVED_FROM
                        | libc::IN_MOVED_TO | libc::IN_MODIFY | libc::IN_ATTRIB
                        | libc::IN_DELETE_SELF | libc::IN_MOVE_SELF,
                );
                current = want;
            }
            let mut pfd = libc::pollfd { fd, events: libc::POLLIN, revents: 0 };
            let ready = libc::poll(&mut pfd, 1, 500);
            if ready > 0 && pfd.revents & libc::POLLIN != 0 {
                let mut buf = [0u8; 8192];
                loop {
                    let n = libc::read(fd, buf.as_mut_ptr() as *mut _, buf.len());
                    if n <= 0 { break; }
                }
                // debounce bursts
                std::thread::sleep(std::time::Duration::from_millis(250));
                loop {
                    let n = libc::read(fd, buf.as_mut_ptr() as *mut _, buf.len());
                    if n <= 0 { break; }
                }
                if tx.send(()).is_err() { return; }
            }
        }
    });
    rx
}


fn entry_status(entry: &Entry) -> Option<StatusBadge> {
    StatusBadge::resolve(
        entry.broken_link,
        entry.locked,
        entry.is_symlink,
        entry.name.starts_with('.'),
    )
}

fn entry_icon(entry: &Entry, height: f32, halo_bg: Rgba) -> AnyElement {
    let is_hidden = entry.name.starts_with('.');
    let status = entry_status(entry);
    if entry.is_dir {
        neo_folder_icon(
            FolderKind::from_path(&entry.path, &home_dir()),
            is_hidden, status, height, halo_bg,
        ).into_any_element()
    } else {
        let ext = entry.path.extension()
            .map(|e| e.to_string_lossy().into_owned())
            .unwrap_or_default();
        // tiled-project style double extensions
        let ext_key = if entry.name.contains(".tiled-") {
            "tiled-project".to_string()
        } else {
            ext.clone()
        };
        let category = FileCategory::from_extension(&ext_key);
        let badge = badge_label_for_extension(&ext_key);
        neo_file_icon(category, badge.as_deref(), is_hidden, status, height, halo_bg)
            .into_any_element()
    }
}

// ------------------------------------------------------------------- app
struct Neo {
    cwd: PathBuf,
    entries: Vec<Entry>,
    visible: Vec<usize>,
    item_sizes: Rc<Vec<Size<Pixels>>>,
    grid_sizes: Rc<Vec<Size<Pixels>>>,
    grid_cols: usize,
    history: Vec<PathBuf>,
    history_ix: usize,
    selected: HashSet<PathBuf>,
    view: ViewMode,
    show_hidden: bool,
    query: String,
    search: Entity<InputState>,
    scroll: VirtualListScrollHandle,
    grid_scroll: VirtualListScrollHandle,
    focus: FocusHandle,
    error: Option<String>,
    status_msg: Option<String>,
    clipboard: Option<(ClipMode, Vec<PathBuf>)>,
    menu: Option<(Point<Pixels>, bool)>, // (position, on_item)
    menu_sub_open: bool,
    rename_target: Option<PathBuf>,
    rename_input: Entity<InputState>,
    confirm_delete: Option<Vec<PathBuf>>,
    undo_stack: Vec<UndoAction>,
    last_clicked_ix: Option<usize>,
    thumbs: HashMap<PathBuf, PathBuf>,
    thumbs_pending: HashSet<PathBuf>,
    disk: Option<(String, u64, u64, u64)>,
    tabs: Vec<TabSnapshot>,
    active_tab: usize,
    bookmarks: Vec<PathBuf>,
    mounts: Vec<Mount>,
    open_with: Option<(PathBuf, String, Vec<DesktopApp>)>,
    properties: Option<PathBuf>,
    props_size: Option<(u64, usize)>,
    props_size_for: Option<PathBuf>,
    busy: Option<String>,
    sort: SortMode,
    sort_desc: bool,
    folders_first: bool,
    sort_menu_open: bool,
    theme_menu_open: bool,
    settings_open: bool,
    theme_ix: usize,
    recent_mode: bool,
    recursive: bool,
    search_gen: u64,
    job: Option<Arc<JobShared>>,
    load_gen: u64,
    show_inspector: bool,
    inspector_tab: u8,
    editing_path: bool,
    path_input: Entity<InputState>,
    tags: HashMap<PathBuf, String>,
    tag_filter: Option<String>,
    copied_feedback: bool,
    show_sidebar: bool,
    sidebar_anim: u64,
    inspector_anim: u64,
    browsers: Vec<DesktopApp>,
    palette_open: bool,
    palette_input: Entity<InputState>,
    palette_query: String,
    palette_ix: usize,
    bulk_open: bool,
    bulk_input: Entity<InputState>,
    quicklook: bool,
    category_filter: Option<&'static str>,
    tree_expanded: HashSet<PathBuf>,
    crumb_menu: Option<PathBuf>,
    disks: Vec<(PathBuf, u64, u64, u64)>,
    analyzer: Option<Vec<(PathBuf, u64, bool)>>,
    analyzer_loading: bool,
    ai_open: bool,
    ai_busy: bool,
    ai_result: Option<String>,
    ai_key_input: Entity<InputState>,
    settings_saved: String,
    picker: bool,
    picker_dir: bool,
    picker_save: bool,
    save_name_input: Entity<InputState>,
    watched: Arc<Mutex<PathBuf>>,
    _subs: Vec<Subscription>,
}

impl Neo {
    fn new(window: &mut Window, cx: &mut Context<Self>, open_rx: mpsc::Receiver<PathBuf>) -> Self {
        let search = cx.new(|cx| InputState::new(window, cx).placeholder("Cari…"));
        let sub = cx.subscribe_in(&search, window, |this, state, event, _, cx| {
            if matches!(event, InputEvent::Change) {
                this.query = state.read(cx).value().to_string();
                this.on_query_changed(cx);
            }
        });
        let args: Vec<String> = std::env::args().skip(1).collect();
        let picker = args.iter().any(|a| a == "--picker");
        let picker_dir = args.iter().any(|a| a == "--picker-dir");
        let picker_save = args.iter().any(|a| a == "--picker-save");
        let picker_name = args.iter()
            .find_map(|a| a.strip_prefix("--picker-name=").map(|v| v.to_string()))
            .unwrap_or_default();
        let start = args.iter().find(|a| !a.starts_with("--"))
            .map(PathBuf::from).filter(|p| p.is_dir()).unwrap_or_else(home_dir);
        let rename_input = cx.new(|cx| InputState::new(window, cx).placeholder("Nama baru"));
        let palette_input = cx.new(|cx| InputState::new(window, cx).placeholder("Ketik perintah…"));
        let palette_sub = cx.subscribe_in(&palette_input, window, |this, state, event, _, cx| {
            if matches!(event, InputEvent::Change) {
                this.palette_query = state.read(cx).value().to_string();
                this.palette_ix = 0;
                cx.notify();
            }
        });
        let bulk_input = cx.new(|cx| InputState::new(window, cx).placeholder("Awalan nama, mis. Foto"));
        let ai_key_input = cx.new(|cx| InputState::new(window, cx).placeholder("Tempel API key (sk-…)"));
        let save_name_input = cx.new(|cx| InputState::new(window, cx).placeholder("Nama berkas"));
        if !picker_name.is_empty() {
            save_name_input.update(cx, |state, cx| state.set_value(picker_name.clone(), window, cx));
        }
        let saved = load_settings();
        let set_bool = |k: &str, d: bool| saved.get(k).map(|v| v == "1").unwrap_or(d);
        let path_input = cx.new(|cx| InputState::new(window, cx).placeholder("Ketik jalur lalu Enter…"));
        let mut neo = Self {
            cwd: start.clone(),
            entries: Vec::new(),
            visible: Vec::new(),
            item_sizes: Rc::new(Vec::new()),
            grid_sizes: Rc::new(Vec::new()),
            grid_cols: 5,
            history: vec![start.clone()],
            history_ix: 0,
            selected: HashSet::new(),
            view: if saved.get("view").map(|v| v == "list").unwrap_or(false) {
                ViewMode::List
            } else { ViewMode::Grid },
            show_hidden: set_bool("hidden", false),
            query: String::new(),
            search,
            scroll: VirtualListScrollHandle::new(),
            grid_scroll: VirtualListScrollHandle::new(),
            focus: cx.focus_handle(),
            error: None,
            status_msg: None,
            clipboard: None,
            menu: None,
            menu_sub_open: false,
            rename_target: None,
            rename_input,
            confirm_delete: None,
            undo_stack: Vec::new(),
            last_clicked_ix: None,
            thumbs: HashMap::new(),
            thumbs_pending: HashSet::new(),
            disk: None,
            tabs: Vec::new(),
            active_tab: 0,
            bookmarks: load_bookmarks(),
            mounts: list_mounts(),
            open_with: None,
            properties: None,
            props_size: None,
            props_size_for: None,
            busy: None,
            sort: match saved.get("sort").map(|v| v.as_str()) {
                Some("date") => SortMode::Date,
                Some("created") => SortMode::Created,
                Some("extension") => SortMode::Extension,
                Some("size") => SortMode::Size,
                Some("kind") => SortMode::Kind,
                _ => SortMode::Name,
            },
            sort_desc: set_bool("sort_desc", false),
            folders_first: set_bool("folders_first", true),
            sort_menu_open: false,
            theme_menu_open: false,
            settings_open: std::env::var("NEO_SETTINGS").is_ok(),
            theme_ix: { let ix = saved.get("theme").and_then(|v| v.parse::<usize>().ok()).unwrap_or(0) % THEMES.len(); set_theme(ix); sync_kit_theme(cx); ix },
            recent_mode: false,
            recursive: false,
            search_gen: 0,
            job: None,
            load_gen: 0,
            show_inspector: set_bool("inspector", true),
            inspector_tab: 0,
            editing_path: false,
            path_input,
            tags: load_tags(),
            tag_filter: None,
            copied_feedback: false,
            show_sidebar: set_bool("sidebar", true),
            sidebar_anim: 0,
            inspector_anim: 0,
            browsers: detect_browsers(),
            palette_open: false,
            palette_input,
            palette_query: String::new(),
            palette_ix: 0,
            bulk_open: false,
            bulk_input,
            quicklook: false,
            category_filter: None,
            tree_expanded: [PathBuf::from("::this-pc")].into_iter().collect(),
            crumb_menu: None,
            disks: Vec::new(),
            analyzer: None,
            analyzer_loading: false,
            ai_open: false,
            ai_busy: false,
            ai_result: None,
            ai_key_input,
            settings_saved: String::new(),
            picker,
            picker_dir,
            picker_save,
            save_name_input,
            watched: Arc::new(Mutex::new(start.clone())),
            _subs: vec![sub, palette_sub],
        };
        neo.tabs = vec![neo.snapshot()];
        neo.reload();
        // single-instance: open forwarded paths as new tabs
        let open_rx = Arc::new(Mutex::new(open_rx));
        cx.spawn(async move |this, cx| {
            loop {
                let rx = open_rx.clone();
                let path = cx.background_spawn(async move {
                    rx.lock().unwrap().recv().ok()
                }).await;
                let Some(path) = path else { break };
                let _ = this.update(cx, |neo, cx| {
                    if neo.cwd == path && neo.tabs.len() == 1 {
                        neo.reload();
                    } else {
                        neo.new_tab(path, cx);
                    }
                    cx.notify();
                });
            }
        }).detach();
        // file watcher: auto-refresh active folder, keep selection
        let watch_rx = Arc::new(Mutex::new(spawn_watcher(neo.watched.clone())));
        cx.spawn(async move |this, cx| {
            loop {
                let rx = watch_rx.clone();
                let event = cx.background_spawn(async move {
                    rx.lock().unwrap().recv().ok()
                }).await;
                if event.is_none() { break; }
                let _ = this.update(cx, |neo, cx| {
                    if !neo.recent_mode && neo.tag_filter.is_none()
                        && neo.query.is_empty() && neo.job.is_none() {
                        let keep = neo.selected.clone();
                        neo.reload();
                        neo.selected = keep.into_iter()
                            .filter(|path| neo.entries.iter().any(|e| &e.path == path))
                            .collect();
                        neo.refresh_visible();
                    }
                    cx.notify();
                });
            }
        }).detach();
        neo
    }

    fn reload(&mut self) {
        if let Ok(mut watched) = self.watched.lock() {
            *watched = self.cwd.clone();
        }
        if let Some(tag) = &self.tag_filter {
            self.entries = self.tags.iter()
                .filter(|(_, t)| *t == tag)
                .filter_map(|(path, _)| entry_of(path.clone()))
                .collect();
            self.error = None;
            self.selected.clear();
            self.disk = disk_info(&home_dir());
            self.mounts = list_mounts();
            self.disks = all_disks(&self.mounts);
            self.refresh_visible();
            return;
        }
        if self.recent_mode {
            self.entries = recent_entries();
            self.error = None;
            self.selected.clear();
            self.disk = disk_info(&home_dir());
            self.mounts = list_mounts();
            self.disks = all_disks(&self.mounts);
            self.refresh_visible();
            return;
        }
        match load_dir(&self.cwd) {
            Ok(entries) => { self.entries = entries; self.error = None; }
            Err(e) => { self.entries = Vec::new(); self.error = Some(e); }
        }
        self.selected.clear();
        self.disk = disk_info(&self.cwd);
        self.mounts = list_mounts();
        self.disks = all_disks(&self.mounts);
        self.refresh_visible();
    }


    fn run_job(&mut self, label: String, bytes: bool,
               job: impl FnOnce(&JobShared) -> JobOutcome + Send + 'static,
               cx: &mut Context<Self>) {
        let shared = JobShared::new(label, bytes);
        self.job = Some(shared.clone());
        self.status_msg = None;
        cx.notify();
        // progress poller
        let poll = shared.clone();
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_spawn(async {
                    std::thread::sleep(std::time::Duration::from_millis(120));
                }).await;
                if poll.finished.load(Ordering::Relaxed) { break; }
                if this.update(cx, |_, cx| cx.notify()).is_err() { break; }
            }
        }).detach();
        cx.spawn(async move |this, cx| {
            let worker = shared.clone();
            let outcome = cx.background_spawn(async move {
                let outcome = job(&worker);
                worker.finished.store(true, Ordering::Relaxed);
                outcome
            }).await;
            let _ = this.update(cx, |neo, cx| {
                neo.job = None;
                if let Some(undo) = outcome.undo {
                    neo.undo_stack.push(undo);
                }
                if outcome.clear_clipboard {
                    neo.clipboard = None;
                }
                neo.status_msg = Some(outcome.message);
                neo.reload();
                cx.notify();
            });
        }).detach();
    }

    fn reload_async(&mut self, cx: &mut Context<Self>) {
        self.load_gen += 1;
        let generation = self.load_gen;
        let cwd = self.cwd.clone();
        let recent = self.recent_mode;
        cx.spawn(async move |this, cx| {
            let loaded = cx.background_spawn(async move {
                if recent {
                    Ok(recent_entries())
                } else {
                    load_dir(&cwd)
                }
            }).await;
            let _ = this.update(cx, |neo, cx| {
                if neo.load_gen != generation { return; }
                match loaded {
                    Ok(entries) => { neo.entries = entries; neo.error = None; }
                    Err(e) => { neo.entries = Vec::new(); neo.error = Some(e); }
                }
                neo.selected.clear();
                neo.disk = disk_info(&neo.cwd);
                neo.mounts = list_mounts();
                neo.disks = all_disks(&neo.mounts);
                neo.refresh_visible();
                cx.notify();
            });
        }).detach();
    }

    fn refresh_visible(&mut self) {
        let q = self.query.to_ascii_lowercase();
        let mut vis: Vec<usize> = self.entries.iter().enumerate()
            .filter(|(_, e)| self.recent_mode || self.tag_filter.is_some() || self.show_hidden || !e.name.starts_with('.'))
            .filter(|(_, e)| q.is_empty() || self.recursive
                || e.name.to_ascii_lowercase().contains(&q))
            .filter(|(_, e)| self.category_filter
                .map(|c| category_of(e) == c).unwrap_or(true))
            .map(|(i, _)| i)
            .collect();
        let entries = &self.entries;
        let (sort, desc, folders_first) = (self.sort, self.sort_desc, self.folders_first);
        if !self.recent_mode && self.tag_filter.is_none() {
            vis.sort_unstable_by(|&a, &b| {
                let (ea, eb) = (&entries[a], &entries[b]);
                let base = match sort {
                    SortMode::Name => cmp_natural(&ea.name, &eb.name),
                    SortMode::Date => ea.modified.cmp(&eb.modified)
                        .then_with(|| cmp_natural(&ea.name, &eb.name)),
                    SortMode::Created => ea.created.cmp(&eb.created)
                        .then_with(|| cmp_natural(&ea.name, &eb.name)),
                    SortMode::Size => ea.size.cmp(&eb.size)
                        .then_with(|| cmp_natural(&ea.name, &eb.name)),
                    SortMode::Kind => ea.kind.cmp(&eb.kind)
                        .then_with(|| cmp_natural(&ea.name, &eb.name)),
                    SortMode::Extension => {
                        let ext = |e: &Entry| e.path.extension()
                            .map(|x| x.to_string_lossy().to_ascii_lowercase())
                            .unwrap_or_default();
                        ext(ea).cmp(&ext(eb))
                            .then_with(|| cmp_natural(&ea.name, &eb.name))
                    }
                };
                let base = if desc { base.reverse() } else { base };
                if folders_first {
                    eb.is_dir.cmp(&ea.is_dir).then(base)
                } else {
                    base
                }
            });
        }
        self.visible = vis;
        self.item_sizes = Rc::new(vec![size(px(600.), px(37.)); self.visible.len()]);
        self.rebuild_grid_sizes();
    }

    fn rebuild_grid_sizes(&mut self) {
        let rows = self.visible.len().div_ceil(self.grid_cols.max(1));
        self.grid_sizes = Rc::new(vec![size(px(600.), px(104.)); rows]);
    }


    fn snapshot(&self) -> TabSnapshot {
        TabSnapshot {
            cwd: self.cwd.clone(),
            history: self.history.clone(),
            history_ix: self.history_ix,
            view: self.view,
            show_hidden: self.show_hidden,
            selected: self.selected.clone(),
            sort: self.sort,
            sort_desc: self.sort_desc,
        }
    }

    fn apply_snapshot(&mut self, snap: TabSnapshot) {
        self.cwd = snap.cwd;
        self.history = snap.history;
        self.history_ix = snap.history_ix;
        self.view = snap.view;
        self.show_hidden = snap.show_hidden;
        self.sort = snap.sort;
        self.sort_desc = snap.sort_desc;
        self.recent_mode = false;
        self.query.clear();
        self.menu = None;
        self.reload();
        self.selected = snap.selected;
    }

    fn sync_active_tab(&mut self) {
        if self.active_tab < self.tabs.len() {
            self.tabs[self.active_tab] = self.snapshot();
        }
    }

    fn switch_tab(&mut self, ix: usize, cx: &mut Context<Self>) {
        if ix == self.active_tab || ix >= self.tabs.len() { return; }
        self.sync_active_tab();
        self.active_tab = ix;
        let snap = self.tabs[ix].clone();
        self.apply_snapshot(snap);
        cx.notify();
    }

    fn new_tab(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        self.sync_active_tab();
        self.tabs.push(TabSnapshot {
            cwd: path.clone(),
            history: vec![path],
            history_ix: 0,
            view: self.view,
            show_hidden: self.show_hidden,
            selected: HashSet::new(),
            sort: self.sort,
            sort_desc: self.sort_desc,
        });
        self.active_tab = self.tabs.len() - 1;
        let snap = self.tabs[self.active_tab].clone();
        self.apply_snapshot(snap);
        cx.notify();
    }

    fn close_tab(&mut self, ix: usize, cx: &mut Context<Self>) {
        if self.tabs.len() <= 1 { return; }
        self.sync_active_tab();
        self.tabs.remove(ix);
        if self.active_tab >= self.tabs.len() {
            self.active_tab = self.tabs.len() - 1;
        } else if ix < self.active_tab {
            self.active_tab -= 1;
        }
        let snap = self.tabs[self.active_tab].clone();
        self.apply_snapshot(snap);
        cx.notify();
    }

    fn add_bookmark(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        if self.bookmarks.contains(&path) {
            self.status_msg = Some(format!("{} sudah disematkan", path.display()));
        } else {
            self.bookmarks.push(path.clone());
            save_bookmarks(&self.bookmarks);
            self.status_msg = Some(format!("Disematkan: {}", path.display()));
        }
        cx.notify();
    }

    fn remove_bookmark(&mut self, path: &Path, cx: &mut Context<Self>) {
        self.bookmarks.retain(|p| p != path);
        save_bookmarks(&self.bookmarks);
        self.status_msg = Some(format!("Sematan dihapus: {}", path.display()));
        cx.notify();
    }

    fn navigate(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        self.recent_mode = false;
        self.tag_filter = None;
        if !path.is_dir() { return; }
        self.history.truncate(self.history_ix + 1);
        self.history.push(path.clone());
        self.history_ix = self.history.len() - 1;
        self.cwd = path;
        self.status_msg = None;
        self.reload_async(cx);
        cx.notify();
    }

    fn go_history(&mut self, delta: isize, cx: &mut Context<Self>) {
        let next = self.history_ix as isize + delta;
        if next < 0 || next as usize >= self.history.len() { return; }
        self.history_ix = next as usize;
        self.cwd = self.history[self.history_ix].clone();
        self.reload_async(cx);
        cx.notify();
    }

    fn picker_confirm(&mut self, cx: &mut Context<Self>) {
        if self.picker_dir {
            let path = self.selected_entry().filter(|e| e.is_dir)
                .map(|e| e.path).unwrap_or_else(|| self.cwd.clone());
            println!("{}", path.display());
            std::process::exit(0);
        }
        if self.picker_save {
            let mut name = self.save_name_input.read(cx).value().to_string();
            if name.trim().is_empty() {
                if let Some(sel) = self.selected_entry().filter(|e| !e.is_dir) {
                    name = sel.name.clone();
                }
            }
            let name = name.trim();
            if name.is_empty() { return; }
            println!("{}", self.cwd.join(name).display());
            std::process::exit(0);
        }
        let files: Vec<PathBuf> = self.selected_paths().into_iter()
            .filter(|p| !p.is_dir()).collect();
        if files.is_empty() { return; }
        for f in files { println!("{}", f.display()); }
        std::process::exit(0);
    }

    fn open_entry(&mut self, entry: &Entry, cx: &mut Context<Self>) {
        if self.picker && !entry.is_dir {
            if self.picker_dir {
                return; // mode folder: berkas tidak bisa dipilih
            }
            if self.picker_save {
                // klik ganda berkas lama = simpan menimpa nama itu
                println!("{}", entry.path.display());
                std::process::exit(0);
            }
            println!("{}", entry.path.display());
            std::process::exit(0);
        }
        record_recent(&entry.path);
        if entry.is_dir {
            self.navigate(entry.path.clone(), cx);
        } else {
            open_with_default(&entry.path);
        }
    }

    fn click_entry(&mut self, path: PathBuf, clicks: usize, mods: Modifiers, cx: &mut Context<Self>) {
        let ix = self.visible.iter().position(|&i| self.entries[i].path == path);
        if clicks >= 2 && !mods.control && !mods.shift {
            if let Some(e) = self.entries.iter().find(|e| e.path == path).cloned() {
                self.open_entry(&e, cx);
            }
            return;
        }
        if mods.shift {
            if let (Some(a), Some(b)) = (self.last_clicked_ix, ix) {
                let (lo, hi) = (a.min(b), a.max(b));
                if !mods.control { self.selected.clear(); }
                for i in lo..=hi {
                    self.selected.insert(self.entries[self.visible[i]].path.clone());
                }
            }
        } else if mods.control {
            if !self.selected.remove(&path) {
                self.selected.insert(path.clone());
            }
            self.last_clicked_ix = ix;
        } else {
            self.selected.clear();
            self.selected.insert(path.clone());
            self.last_clicked_ix = ix;
        }
        if self.picker_save {
            if let Some(name) = path.file_name().map(|n| n.to_string_lossy().to_string()) {
                if !path.is_dir() {
                    // nama diisi lewat render berikutnya tidak bisa (butuh window);
                    // simpan ke status dan pakai saat konfirmasi bila input kosong
                    self.status_msg = Some(name);
                }
            }
        }
        cx.notify();
    }

    fn selected_paths(&self) -> Vec<PathBuf> {
        self.visible.iter()
            .map(|&i| self.entries[i].path.clone())
            .filter(|p| self.selected.contains(p))
            .collect()
    }

    fn do_copy(&mut self, mode: ClipMode, cx: &mut Context<Self>) {
        let paths = self.selected_paths();
        if paths.is_empty() { return; }
        cx.write_to_clipboard(ClipboardItem {
            entries: vec![ClipboardEntry::ExternalPaths(ExternalPaths(
                paths.iter().cloned().collect(),
            ))],
        });
        self.status_msg = Some(format!(
            "{} {} item",
            if mode == ClipMode::Copy { "Disalin" } else { "Dipotong" },
            paths.len(),
        ));
        self.clipboard = Some((mode, paths));
        cx.notify();
    }

    fn do_paste(&mut self, cx: &mut Context<Self>) {
        let (mode, paths) = match &self.clipboard {
            Some((m, p)) => (*m, p.clone()),
            None => {
                // fall back to system clipboard file paths (copy from other apps)
                let sys = cx.read_from_clipboard().and_then(|item| {
                    item.entries().iter().find_map(|e| match e {
                        ClipboardEntry::ExternalPaths(p) => Some(p.paths().to_vec()),
                        _ => None,
                    })
                });
                match sys {
                    Some(p) if !p.is_empty() => (ClipMode::Copy, p),
                    _ => {
                        self.status_msg = Some("Tidak ada yang bisa ditempel".into());
                        cx.notify();
                        return;
                    }
                }
            }
        };
        let cwd = self.cwd.clone();
        let label = match mode {
            ClipMode::Copy => "Menyalin…".to_string(),
            ClipMode::Cut => "Memindah…".to_string(),
        };
        self.run_job(label, true, move |job| {
            job.total.store(total_size(&paths), Ordering::Relaxed);
            let mut done = 0;
            let mut moved: Vec<(PathBuf, PathBuf)> = Vec::new();
            let mut errors = Vec::new();
            for src in &paths {
                if job.cancelled() { break; }
                if !src.exists() { continue; }
                if mode == ClipMode::Cut && src.parent() == Some(cwd.as_path()) { continue; }
                if cwd.starts_with(src) && src.is_dir() {
                    errors.push(format!("{}: tidak bisa ke dalam dirinya", src.display()));
                    continue;
                }
                let name = src.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                let dest = unique_dest(&cwd, &name);
                let result = match mode {
                    ClipMode::Copy => copy_recursive_progress(src, &dest, job),
                    ClipMode::Cut => move_path_progress(src, &dest, job),
                };
                match result {
                    Ok(()) => {
                        done += 1;
                        if mode == ClipMode::Cut { moved.push((src.clone(), dest)); }
                    }
                    Err(e) => errors.push(format!("{}: {e}", src.display())),
                }
            }
            let cancelled = job.cancelled();
            JobOutcome {
                message: if cancelled {
                    format!("Dibatalkan, {done} item selesai")
                } else if errors.is_empty() {
                    format!("Ditempel {done} item")
                } else {
                    format!("Ditempel {done} item, gagal: {}", errors.join("; "))
                },
                undo: if mode == ClipMode::Cut && !moved.is_empty() {
                    Some(UndoAction::Move(moved))
                } else { None },
                clear_clipboard: mode == ClipMode::Cut && done > 0,
            }
        }, cx);
    }

    fn do_trash(&mut self, cx: &mut Context<Self>) {
        let paths = self.selected_paths();
        if paths.is_empty() { return; }
        self.run_job("Memindah ke Sampah…".into(), true, move |job| {
            job.total.store(total_size(&paths), Ordering::Relaxed);
            let mut pairs = Vec::new();
            let mut errors = Vec::new();
            for path in &paths {
                if job.cancelled() { break; }
                match trash_one_progress(path, job) {
                    Ok(dest) => pairs.push((path.clone(), dest)),
                    Err(e) => errors.push(format!("{}: {e}", path.display())),
                }
            }
            let n = pairs.len();
            JobOutcome {
                message: if job.cancelled() {
                    format!("Dibatalkan, {n} item ke Sampah")
                } else if errors.is_empty() {
                    format!("{n} item dipindah ke Sampah · Ctrl+Z untuk urungkan")
                } else {
                    format!("{n} ke Sampah, gagal: {}", errors.join("; "))
                },
                undo: if n > 0 { Some(UndoAction::Trash(pairs)) } else { None },
                clear_clipboard: false,
            }
        }, cx);
    }

    fn do_delete_forever(&mut self, paths: Vec<PathBuf>, cx: &mut Context<Self>) {
        self.confirm_delete = None;
        #[cfg(windows)]
        if paths.len() == 1 && paths[0] == trash_files_dir() {
            let out = std::process::Command::new("powershell")
                .args(["-NoProfile", "-NonInteractive", "-Command",
                       "Clear-RecycleBin -Force -ErrorAction SilentlyContinue"])
                .output();
            self.status_msg = Some(match out {
                Ok(o) if o.status.success() => "Recycle Bin dikosongkan.".into(),
                _ => "Gagal mengosongkan Recycle Bin.".into(),
            });
            self.reload();
            cx.notify();
            return;
        }
        self.run_job("Menghapus permanen…".into(), false, move |job| {
            job.total.store(paths.len() as u64, Ordering::Relaxed);
            let mut n = 0;
            let mut errors = Vec::new();
            for path in &paths {
                if job.cancelled() { break; }
                match delete_recursive(path) {
                    Ok(()) => n += 1,
                    Err(e) => errors.push(format!("{}: {e}", path.display())),
                }
                job.add_done(1);
            }
            JobOutcome {
                message: if job.cancelled() {
                    format!("Dibatalkan, {n} item terhapus")
                } else if errors.is_empty() {
                    format!("{n} item dihapus permanen")
                } else {
                    format!("{n} terhapus, gagal: {}", errors.join("; "))
                },
                undo: None,
                clear_clipboard: false,
            }
        }, cx);
    }

    fn do_undo(&mut self, cx: &mut Context<Self>) {
        let Some(action) = self.undo_stack.pop() else {
            self.status_msg = Some("Tidak ada yang bisa diurungkan".into());
            cx.notify();
            return;
        };
        let mut n = 0;
        match action {
            UndoAction::Trash(pairs) | UndoAction::Move(pairs) => {
                for (orig, current) in pairs {
                    if current.exists() && !orig.exists() {
                        if let Some(parent) = orig.parent() {
                            let _ = std::fs::create_dir_all(parent);
                        }
                        if move_path(&current, &orig).is_ok() { n += 1; }
                    }
                }
            }
            UndoAction::Rename(from, to) => {
                if to.exists() && !from.exists() && std::fs::rename(&to, &from).is_ok() { n = 1; }
            }
        }
        self.status_msg = Some(format!("Diurungkan {n} item"));
        self.reload();
        cx.notify();
    }

    fn start_rename(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(entry) = self.selected_entry() {
            let name = entry.name.clone();
            self.rename_target = Some(entry.path.clone());
            self.rename_input.update(cx, |state, cx| {
                state.set_value(name, window, cx);
            });
            let focus = self.rename_input.read(cx).focus_handle(cx);
            window.focus(&focus, cx);
            cx.notify();
        }
    }

    fn commit_rename(&mut self, cx: &mut Context<Self>) {
        let Some(target) = self.rename_target.take() else { return };
        let new_name = self.rename_input.read(cx).value().trim().to_string();
        if new_name.is_empty() || new_name.contains('/') {
            self.status_msg = Some("Nama tidak valid".into());
            cx.notify();
            return;
        }
        let dest = target.with_file_name(&new_name);
        if dest == target { cx.notify(); return; }
        if dest.exists() {
            self.status_msg = Some(format!("'{new_name}' sudah ada"));
            cx.notify();
            return;
        }
        match std::fs::rename(&target, &dest) {
            Ok(()) => {
                self.undo_stack.push(UndoAction::Rename(target, dest.clone()));
                self.status_msg = Some(format!("Diganti nama menjadi {new_name}"));
                self.reload();
                self.selected.insert(dest);
            }
            Err(e) => self.status_msg = Some(format!("Gagal ganti nama: {e}")),
        }
        cx.notify();
    }


    fn ensure_thumbs(&mut self, cx: &mut Context<Self>) {
        if self.thumbs.len() > 300 {
            let current: HashSet<PathBuf> = self.entries.iter().map(|e| e.path.clone()).collect();
            self.thumbs.retain(|path, _| current.contains(path));
        }
        let mut jobs: Vec<(PathBuf, PathBuf, bool)> = Vec::new();
        for entry in &self.entries {
            if !(is_image(entry) || is_video(entry)) { continue; }
            if self.thumbs.contains_key(&entry.path) || self.thumbs_pending.contains(&entry.path) {
                continue;
            }
            let cache = thumb_cache_path(&entry.path);
            if cache.exists() {
                self.thumbs.insert(entry.path.clone(), cache);
            } else if jobs.len() < 80 {
                self.thumbs_pending.insert(entry.path.clone());
                jobs.push((entry.path.clone(), cache, is_video(entry)));
            }
        }
        if jobs.is_empty() { return; }
        cx.spawn(async move |this, cx| {
            let done = cx.background_spawn(async move {
                let mut done = Vec::new();
                for (src, dst, video) in jobs {
                    if generate_thumb(&src, &dst, video) {
                        done.push((src, dst));
                    } else if !video {
                        // Windows tanpa ImageMagick: decode berkas gambar asli
                        done.push((src.clone(), src));
                    }
                }
                done
            }).await;
            let _ = this.update(cx, |neo, cx| {
                for (src, dst) in done {
                    neo.thumbs_pending.remove(&src);
                    neo.thumbs.insert(src, dst);
                }
                neo.thumbs_pending.clear();
                cx.notify();
            });
        }).detach();
    }

    fn drag_paths_for(&self, path: &Path) -> DraggedFiles {
        if self.selected.contains(path) && self.selected.len() > 1 {
            DraggedFiles(self.selected_paths().into_iter()
                .map(|p| { let d = p.is_dir(); (p, d) }).collect())
        } else {
            DraggedFiles(vec![(path.to_path_buf(), path.is_dir())])
        }
    }

    fn drop_into(&mut self, target: PathBuf, paths: Vec<PathBuf>, copy: bool, cx: &mut Context<Self>) {
        if target == trash_dir().join("files") && !copy {
            self.run_job("Memindah ke Sampah…".into(), true, move |job| {
                job.total.store(total_size(&paths), Ordering::Relaxed);
                let mut pairs = Vec::new();
                for path in &paths {
                    if job.cancelled() { break; }
                    if let Ok(dest) = trash_one_progress(path, job) {
                        pairs.push((path.clone(), dest));
                    }
                }
                let n = pairs.len();
                JobOutcome {
                    message: format!("{n} item dipindah ke Sampah · Ctrl+Z untuk urungkan"),
                    undo: if n > 0 { Some(UndoAction::Trash(pairs)) } else { None },
                    clear_clipboard: false,
                }
            }, cx);
            return;
        }
        let label = if copy { "Menyalin…".into() } else { "Memindah…".into() };
        self.run_job(label, true, move |job| {
            job.total.store(total_size(&paths), Ordering::Relaxed);
            let mut done = 0;
            let mut moved: Vec<(PathBuf, PathBuf)> = Vec::new();
            let mut errors = Vec::new();
            for src in &paths {
                if job.cancelled() { break; }
                if !src.exists() || src == &target { continue; }
                if !copy && src.parent() == Some(target.as_path()) { continue; }
                if target.starts_with(src) && src.is_dir() {
                    errors.push(format!("{}: tidak bisa ke dalam dirinya", src.display()));
                    continue;
                }
                let name = src.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                let dest = unique_dest(&target, &name);
                let result = if copy {
                    copy_recursive_progress(src, &dest, job)
                } else {
                    move_path_progress(src, &dest, job)
                };
                match result {
                    Ok(()) => {
                        done += 1;
                        if !copy { moved.push((src.clone(), dest)); }
                    }
                    Err(e) => errors.push(format!("{}: {e}", src.display())),
                }
            }
            JobOutcome {
                message: if job.cancelled() {
                    format!("Dibatalkan, {done} item selesai")
                } else if errors.is_empty() {
                    format!("{} {done} item ke {}", if copy { "Disalin" } else { "Dipindah" }, target.display())
                } else {
                    format!("{done} item, gagal: {}", errors.join("; "))
                },
                undo: if !moved.is_empty() { Some(UndoAction::Move(moved)) } else { None },
                clear_clipboard: false,
            }
        }, cx);
    }

    fn run_archive_job(&mut self, label: String, job: impl FnOnce() -> Result<String, String> + Send + 'static, cx: &mut Context<Self>) {
        self.busy = Some(label);
        self.status_msg = None;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let result = cx.background_spawn(async move { job() }).await;
            let _ = this.update(cx, |neo, cx| {
                neo.busy = None;
                neo.status_msg = Some(match result {
                    Ok(msg) => msg,
                    Err(e) => format!("Gagal: {e}"),
                });
                neo.reload();
                cx.notify();
            });
        }).detach();
    }

    fn compress(&mut self, tar_gz: bool, cx: &mut Context<Self>) {
        let paths = self.selected_paths();
        if paths.is_empty() { return; }
        let cwd = self.cwd.clone();
        let base = if paths.len() == 1 {
            paths[0].file_stem().map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| "Arsip".into())
        } else {
            "Arsip".into()
        };
        let ext = if tar_gz { "tar.gz" } else { "zip" };
        let dest = unique_dest(&cwd, &format!("{base}.{ext}"));
        let names: Vec<String> = paths.iter()
            .filter_map(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
            .collect();
        let dest_label = dest.file_name().unwrap().to_string_lossy().into_owned();
        self.run_archive_job(format!("Mengompres ke {dest_label}…"), move || {
            let out = std::process::Command::new(if cfg!(windows) { "tar" } else { "bsdtar" })
                .arg("-a").arg("-cf").arg(&dest)
                .args(&names)
                .current_dir(&cwd)
                .output()
                .map_err(|e| e.to_string())?;
            if out.status.success() {
                Ok(format!("Arsip dibuat: {dest_label}"))
            } else {
                let _ = std::fs::remove_file(&dest);
                Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
            }
        }, cx);
    }

    fn compress_7z(&mut self, cx: &mut Context<Self>) {
        let paths = self.selected_paths();
        if paths.is_empty() { return; }
        let cwd = self.cwd.clone();
        let base = if paths.len() == 1 {
            paths[0].file_stem().map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| "Arsip".into())
        } else { "Arsip".into() };
        let dest = unique_dest(&cwd, &format!("{base}.7z"));
        let names: Vec<String> = paths.iter()
            .filter_map(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
            .collect();
        let dest_label = dest.file_name().unwrap().to_string_lossy().into_owned();
        self.run_archive_job(format!("Mengompres ke {dest_label}…"), move || {
            let out = std::process::Command::new("7z")
                .arg("a").arg(&dest).args(&names)
                .current_dir(&cwd).output().map_err(|e| e.to_string())?;
            if out.status.success() {
                Ok(format!("Arsip dibuat: {dest_label}"))
            } else {
                let _ = std::fs::remove_file(&dest);
                Err("7z gagal mengompres.".into())
            }
        }, cx);
    }

    /// Zstandard multithread: metode tercepat & stabil (dipakai Arch,
    /// Fedora, kernel). tar dipipe ke zstd -T0 (semua core).
    fn compress_zst(&mut self, cx: &mut Context<Self>) {
        let paths = self.selected_paths();
        if paths.is_empty() { return; }
        let cwd = self.cwd.clone();
        let base = if paths.len() == 1 {
            paths[0].file_stem().map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| "Arsip".into())
        } else { "Arsip".into() };
        let dest = unique_dest(&cwd, &format!("{base}.tar.zst"));
        let names: Vec<String> = paths.iter()
            .filter_map(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
            .collect();
        let dest_label = dest.file_name().unwrap().to_string_lossy().into_owned();
        self.run_archive_job(format!("Mengompres ke {dest_label}…"), move || {
            let mut tar = std::process::Command::new("tar")
                .arg("-cf").arg("-").args(&names)
                .current_dir(&cwd)
                .stdout(std::process::Stdio::piped())
                .spawn().map_err(|e| e.to_string())?;
            let tar_out = tar.stdout.take().unwrap();
            let zst = std::process::Command::new("zstd")
                .args(["-T0", "-3", "-q", "-f", "-o"])
                .arg(&dest)
                .stdin(tar_out)
                .output().map_err(|e| e.to_string())?;
            let tar_status = tar.wait().map_err(|e| e.to_string())?;
            if zst.status.success() && tar_status.success() {
                Ok(format!("Arsip dibuat: {dest_label}"))
            } else {
                let _ = std::fs::remove_file(&dest);
                Err("zstd gagal mengompres.".into())
            }
        }, cx);
    }

    fn extract(&mut self, cx: &mut Context<Self>) {
        let Some(entry) = self.selected_entry().filter(|e| !e.is_dir && is_archive(&e.path)) else {
            return;
        };
        let src = entry.path.clone();
        let cwd = self.cwd.clone();
        let dest = unique_dest(&cwd, &archive_stem(&src));
        let dest_label = dest.file_name().unwrap().to_string_lossy().into_owned();
        self.run_archive_job(format!("Mengekstrak {}…", entry.name), move || {
            std::fs::create_dir_all(&dest).map_err(|e| e.to_string())?;
            // Rantai fallback: bsdtar (libarchive, paling luas) -> 7z -> unrar.
            let attempts: Vec<Vec<String>> = vec![
                vec![if cfg!(windows) { "tar".into() } else { "bsdtar".into() }, "-xf".into(), src.display().to_string(),
                     "-C".into(), dest.display().to_string()],
                vec!["7z".into(), "x".into(), "-y".into(),
                     format!("-o{}", dest.display()), src.display().to_string()],
                vec!["unrar".into(), "x".into(), "-y".into(),
                     src.display().to_string(), format!("{}/", dest.display())],
            ];
            let mut last_err = String::new();
            for cmd in attempts {
                let out = std::process::Command::new(&cmd[0]).args(&cmd[1..]).output();
                match out {
                    Ok(out) if out.status.success() => {
                        return Ok(format!("Diekstrak ke {dest_label}"));
                    }
                    Ok(out) => {
                        last_err = String::from_utf8_lossy(&out.stderr)
                            .trim().lines().last().unwrap_or("").to_string();
                    }
                    Err(e) => last_err = e.to_string(),
                }
            }
            Err(if last_err.is_empty() {
                "Format arsip tidak dikenali / arsip berpassword.".into()
            } else { last_err })
        }, cx);
    }

    fn show_open_with(&mut self, cx: &mut Context<Self>) {
        if let Some(entry) = self.selected_entry().filter(|e| !e.is_dir) {
            let mime = mime_of(&entry.path);
            let apps = apps_for_mime(&mime);
            self.open_with = Some((entry.path, mime, apps));
            cx.notify();
        }
    }

    fn show_properties(&mut self, cx: &mut Context<Self>) {
        let path = self.selected_entry().map(|e| e.path).unwrap_or_else(|| self.cwd.clone());
        self.properties = Some(path.clone());
        self.props_size = None;
        if path.is_dir() {
            cx.spawn(async move |this, cx| {
                let size = cx.background_spawn(async move { dir_size(&path) }).await;
                let _ = this.update(cx, |neo, cx| {
                    neo.props_size = Some(size);
                    cx.notify();
                });
            }).detach();
        }
        cx.notify();
    }


    fn on_query_changed(&mut self, cx: &mut Context<Self>) {
        self.search_gen += 1;
        if self.recursive && !self.query.trim().is_empty() && !self.recent_mode {
            let generation = self.search_gen;
            let root = self.cwd.clone();
            let query = self.query.clone();
            let show_hidden = self.show_hidden;
            self.busy = Some(format!("Mencari \"{query}\" secara rekursif…"));
            cx.spawn(async move |this, cx| {
                let results = cx.background_spawn(async move {
                    recursive_search(&root, &query, show_hidden)
                }).await;
                let _ = this.update(cx, |neo, cx| {
                    if neo.search_gen != generation { return; }
                    neo.busy = None;
                    neo.entries = results;
                    neo.selected.clear();
                    neo.refresh_visible();
                    neo.status_msg = Some(format!("{} hasil pencarian rekursif", neo.visible.len()));
                    cx.notify();
                });
            }).detach();
        } else if self.recursive && self.query.trim().is_empty() {
            self.busy = None;
            self.reload();
        } else {
            self.refresh_visible();
        }
        cx.notify();
    }

    fn toggle_sidebar(&mut self, cx: &mut Context<Self>) {
        self.show_sidebar = !self.show_sidebar;
        self.sidebar_anim += 1;
        cx.notify();
    }

    fn toggle_inspector(&mut self, cx: &mut Context<Self>) {
        self.show_inspector = !self.show_inspector;
        self.inspector_anim += 1;
        cx.notify();
    }

    fn persist_settings(&mut self) {
        let text = format!(
            "view={}\nhidden={}\ninspector={}\nsidebar={}\nsort={}\nsort_desc={}\nfolders_first={}\ntheme={}\n",
            if self.view == ViewMode::List { "list" } else { "grid" },
            self.show_hidden as u8, self.show_inspector as u8,
            self.show_sidebar as u8,
            match self.sort { SortMode::Name => "name", SortMode::Date => "date",
                SortMode::Created => "created", SortMode::Extension => "extension",
                SortMode::Size => "size", SortMode::Kind => "kind" },
            self.sort_desc as u8, self.folders_first as u8, self.theme_ix,
        );
        if text != self.settings_saved {
            self.settings_saved = text.clone();
            if let Some(dir) = settings_file().parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            let _ = std::fs::write(settings_file(), text);
        }
    }

    fn in_trash(&self) -> bool {
        self.cwd == trash_files_dir()
    }

    fn restore_trash(&mut self, cx: &mut Context<Self>) {
        #[cfg(windows)]
        {
            let paths = self.selected_paths();
            let list = paths.iter()
                .map(|p| format!("'{}'", p.display().to_string().replace('\'', "''")))
                .collect::<Vec<_>>().join(",");
            let script = format!(
                "$targets=@({list}); $sh=New-Object -ComObject Shell.Application;                  $bin=$sh.Namespace(10); $n=0; foreach($item in $bin.Items()){{                  if($targets -contains $item.Path){{ foreach($v in $item.Verbs()){{                  if($v.Name -match 'Restore|Pulihkan'){{ $v.DoIt(); $n++ }} }} }} }}; $n");
            let out = std::process::Command::new("powershell")
                .args(["-NoProfile", "-NonInteractive", "-Command", &script]).output();
            let n = out.map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
                .unwrap_or_else(|_| "0".into());
            self.status_msg = Some(format!("{n} berkas dipulihkan dari Recycle Bin."));
            self.selected.clear();
            self.reload();
            cx.notify();
            return;
        }
        #[cfg(not(windows))]
        {
        let info_dir = trash_dir().join("info");
        let mut restored = 0;
        for path in self.selected_paths() {
            let name = path.file_name().map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            let info = info_dir.join(format!("{name}.trashinfo"));
            let original = std::fs::read_to_string(&info).ok()
                .and_then(|t| t.lines()
                    .find_map(|l| l.strip_prefix("Path=").map(|v| v.to_string())));
            if let Some(orig) = original {
                let orig = PathBuf::from(percent_decode(&orig));
                if let Some(parent) = orig.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                let dest = if orig.exists() {
                    unique_dest(orig.parent().unwrap_or(&self.cwd),
                        orig.file_name().unwrap_or_default().to_str().unwrap_or("berkas"))
                } else { orig };
                if std::fs::rename(&path, &dest).is_ok()
                    || (copy_recursive(&path, &dest).is_ok()
                        && delete_recursive(&path).is_ok()) {
                    let _ = std::fs::remove_file(&info);
                    restored += 1;
                }
            }
        }
        self.status_msg = Some(format!("{restored} berkas dipulihkan dari Sampah."));
        self.selected.clear();
        self.reload();
        cx.notify();
        }
    }

    fn open_disk_analyzer(&mut self, cx: &mut Context<Self>) {
        self.analyzer = None;
        self.analyzer_loading = true;
        let root = self.cwd.clone();
        cx.notify();
        cx.spawn(async move |this, cx| {
            let rows = cx.background_spawn(async move { scan_disk_tree(&root) }).await;
            let _ = this.update(cx, |neo, cx| {
                neo.analyzer = Some(rows);
                neo.analyzer_loading = false;
                cx.notify();
            });
        }).detach();
    }

    fn run_ai(&mut self, cx: &mut Context<Self>) {
        let target = self.selected_entry();
        let (name, detail) = match &target {
            Some(e) if e.is_dir => {
                let names: Vec<String> = std::fs::read_dir(&e.path)
                    .map(|rd| rd.flatten().take(60)
                        .map(|i| i.file_name().to_string_lossy().into_owned()).collect())
                    .unwrap_or_default();
                (e.name.clone(), format!("Folder berisi: {}", names.join(", ")))
            }
            Some(e) => {
                let preview = if e.size < 2_000_000 {
                    text_preview_n(&e.path, 60).unwrap_or_default()
                } else { String::new() };
                (e.name.clone(), format!("Jenis {}, ukuran {}. Isi awal:\n{}",
                    e.kind, fmt_size(e.size), preview))
            }
            None => {
                let names: Vec<String> = self.entries.iter().take(60)
                    .map(|e| e.name.clone()).collect();
                (self.cwd.display().to_string(),
                 format!("Folder aktif berisi: {}", names.join(", ")))
            }
        };
        let prompt = format!(
            "Analisis berkas/folder bernama {name}. {detail}\n             Beri: 1) ringkasan singkat, 2) saran nama yang lebih rapi bila perlu,              3) saran pengorganisasian folder. Jangan mengarang isi yang tidak diberikan.");
        self.ai_open = true;
        self.ai_busy = true;
        self.ai_result = None;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let result = cx.background_spawn(async move { ai_ask(&prompt) }).await;
            let _ = this.update(cx, |neo, cx| {
                neo.ai_busy = false;
                neo.ai_result = Some(match result {
                    Ok(text) => text,
                    Err(e) => e,
                });
                cx.notify();
            });
        }).detach();
    }

    fn apply_bulk_rename(&mut self, cx: &mut Context<Self>) {
        let prefix = self.bulk_input.read(cx).value().to_string();
        let prefix = prefix.trim();
        if prefix.is_empty() { return; }
        let mut paths = self.selected_paths();
        paths.sort();
        let width = paths.len().to_string().len().max(2);
        let mut done = 0;
        for (i, path) in paths.iter().enumerate() {
            let ext = path.extension().map(|e| format!(".{}", e.to_string_lossy()))
                .unwrap_or_default();
            let new_name = format!("{prefix}-{:0width$}{ext}", i + 1, width = width);
            let dest = path.with_file_name(&new_name);
            if dest != *path && !dest.exists()
                && std::fs::rename(path, &dest).is_ok() {
                self.undo_stack.push(UndoAction::Rename(path.clone(), dest));
                done += 1;
            }
        }
        self.bulk_open = false;
        self.status_msg = Some(format!("{done} berkas diganti namanya."));
        self.selected.clear();
        self.reload();
        cx.notify();
    }

    fn run_palette_command(&mut self, cmd: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.palette_open = false;
        if cmd != "bulk-rename" {
            // return keyboard focus to the root so shortcuts keep working
            window.focus(&self.focus, cx);
        }
        match cmd {
            "sidebar" => self.toggle_sidebar(cx),
            "inspector" => self.toggle_inspector(cx),
            "grid" => { self.view = ViewMode::Grid; cx.notify(); }
            "list" => { self.view = ViewMode::List; cx.notify(); }
            "hidden" => { self.show_hidden = !self.show_hidden; self.refresh_visible(); cx.notify(); }
            "new-folder" => self.new_folder(cx),
            "new-tab" => { let p = self.cwd.clone(); self.new_tab(p, cx); }
            "terminal" => { open_terminal(&self.cwd.clone()); cx.notify(); }
            "home" => self.navigate(home_dir(), cx),
            "downloads" => self.navigate(home_dir().join("Downloads"), cx),
            "documents" => self.navigate(home_dir().join("Documents"), cx),
            "trash" => self.navigate(trash_files_dir(), cx),
            "bulk-rename" => {
                self.bulk_open = true;
                self.bulk_input.update(cx, |state, cx| state.focus(window, cx));
                cx.notify();
            }
            "quicklook" => { self.quicklook = true; cx.notify(); }
            "properties" => self.show_properties(cx),
            "compress-zip" => self.compress(false, cx),
            "recursive" => { self.recursive = !self.recursive; self.on_query_changed(cx); }
            "disk-analyzer" => self.open_disk_analyzer(cx),
            "ai" => self.run_ai(cx),
            _ => cx.notify(),
        }
    }

    fn menu_action(&mut self, action: MenuAction, window: &mut Window, cx: &mut Context<Self>) {
        self.menu = None;
        match action {
            MenuAction::Open => {
                if let Some(e) = self.selected_entry() { self.open_entry(&e, cx); }
            }
            MenuAction::OpenTerminal => {
                let dir = self.selected_entry().filter(|e| e.is_dir)
                    .map(|e| e.path).unwrap_or_else(|| self.cwd.clone());
                open_terminal(&dir);
                cx.notify();
            }
            MenuAction::Copy => self.do_copy(ClipMode::Copy, cx),
            MenuAction::Cut => self.do_copy(ClipMode::Cut, cx),
            MenuAction::Paste => self.do_paste(cx),
            MenuAction::Rename => self.start_rename(window, cx),
            MenuAction::Trash => self.do_trash(cx),
            MenuAction::DeleteForever => {
                let paths = self.selected_paths();
                if !paths.is_empty() {
                    self.confirm_delete = Some(paths);
                    cx.notify();
                }
            }
            MenuAction::CopyPath => {
                let paths = self.selected_paths();
                let text = if paths.is_empty() {
                    self.cwd.display().to_string()
                } else {
                    paths.iter().map(|p| p.display().to_string()).collect::<Vec<_>>().join("\n")
                };
                cx.write_to_clipboard(ClipboardItem::new_string(text.clone()));
                self.status_msg = Some(format!("Jalur {text} disalin."));
                cx.notify();
            }
            MenuAction::NewFolder => self.new_folder(cx),
            MenuAction::Refresh => { self.reload(); cx.notify(); }
            MenuAction::OpenNewTab => {
                if let Some(e) = self.selected_entry().filter(|e| e.is_dir) {
                    self.new_tab(e.path, cx);
                } else {
                    cx.notify();
                }
            }
            MenuAction::AddBookmark => {
                let path = self.selected_entry().filter(|e| e.is_dir)
                    .map(|e| e.path).unwrap_or_else(|| self.cwd.clone());
                self.add_bookmark(path, cx);
            }
            MenuAction::CompressZip => self.compress(false, cx),
            MenuAction::CompressTarGz => self.compress(true, cx),
            MenuAction::Extract => self.extract(cx),
            MenuAction::OpenWith => self.show_open_with(cx),
            MenuAction::Properties => self.show_properties(cx),
            MenuAction::Compress7z => self.compress_7z(cx),
            MenuAction::CompressZst => self.compress_zst(cx),
            MenuAction::OpenBrowser(ix) => {
                if let Some(app) = self.browsers.get(ix).cloned() {
                    let target = self.selected_entry().map(|e| e.path)
                        .unwrap_or_else(|| self.cwd.clone());
                    launch_exec(&app.exec, &file_uri(&target));
                    self.status_msg = Some(format!("Membuka di {}…", app.name));
                }
                cx.notify();
            }
            MenuAction::CopyUri => {
                let paths = self.selected_paths();
                let text = if paths.is_empty() {
                    file_uri(&self.cwd)
                } else {
                    paths.iter().map(|p| file_uri(p)).collect::<Vec<_>>().join("\n")
                };
                cx.write_to_clipboard(ClipboardItem::new_string(text));
                self.status_msg = Some("URI file:// disalin.".into());
                cx.notify();
            }
            MenuAction::CopyName => {
                let names = self.selected_paths().iter()
                    .filter_map(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
                    .collect::<Vec<_>>().join("\n");
                cx.write_to_clipboard(ClipboardItem::new_string(names));
                self.status_msg = Some("Nama berkas disalin.".into());
                cx.notify();
            }
            MenuAction::Duplicate => {
                for path in self.selected_paths() {
                    let name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
                    let dest = unique_dest(&self.cwd, &name);
                    let _ = copy_recursive(&path, &dest);
                }
                self.reload();
                cx.notify();
            }
            MenuAction::MakeSymlink => {
                for path in self.selected_paths() {
                    let name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
                    let dest = unique_dest(&self.cwd, &format!("{name} (tautan)"));
                    let _ = make_symlink(&path, &dest);
                }
                self.reload();
                cx.notify();
            }
            MenuAction::BulkRename => {
                self.bulk_open = true;
                self.bulk_input.update(cx, |state, cx| state.focus(window, cx));
                cx.notify();
            }
            MenuAction::RestoreTrash => self.restore_trash(cx),
            MenuAction::EmptyTrash => {
                #[cfg(windows)]
                {
                    self.confirm_delete = Some(vec![trash_files_dir()]);
                    cx.notify();
                    return;
                }
                #[cfg(not(windows))]
                {
                let trash = trash_files_dir();
                let paths: Vec<PathBuf> = std::fs::read_dir(&trash)
                    .map(|rd| rd.flatten().map(|e| e.path()).collect())
                    .unwrap_or_default();
                if !paths.is_empty() {
                    self.confirm_delete = Some(paths);
                }
                cx.notify();
                }
            }
            MenuAction::Checksum => {
                if let Some(e) = self.selected_entry().filter(|e| !e.is_dir) {
                    let out = if cfg!(windows) {
                        std::process::Command::new("certutil")
                            .args(["-hashfile"]).arg(&e.path).arg("SHA256").output()
                    } else {
                        std::process::Command::new("sha256sum")
                            .arg(&e.path).output()
                    };
                    if let Ok(out) = out {
                        let hash = String::from_utf8_lossy(&out.stdout)
                            .split_whitespace()
                            .find(|w| w.len() >= 32 && w.chars().all(|c| c.is_ascii_hexdigit()))
                            .unwrap_or("").to_string();
                        cx.write_to_clipboard(ClipboardItem::new_string(hash.clone()));
                        self.status_msg = Some(format!("SHA256 {}… disalin.", &hash[..16.min(hash.len())]));
                    }
                }
                cx.notify();
            }
            MenuAction::QuickLook => { self.quicklook = true; cx.notify(); }
            MenuAction::DiskAnalyzer => self.open_disk_analyzer(cx),
            MenuAction::AiAsk => self.run_ai(cx),
            MenuAction::SelectAll => {
                self.selected = self.visible.iter().map(|&i| self.entries[i].path.clone()).collect();
                cx.notify();
            }
        }
    }

    fn new_folder(&mut self, cx: &mut Context<Self>) {
        let mut candidate = self.cwd.join("Folder Baru");
        let mut n = 2;
        while candidate.exists() {
            candidate = self.cwd.join(format!("Folder Baru {n}"));
            n += 1;
        }
        match std::fs::create_dir(&candidate) {
            Ok(()) => {
                self.status_msg = Some(format!(
                    "Folder baru dibuat di {}",
                    self.cwd.display()
                ));
                self.reload();
                self.selected.insert(candidate);
            }
            Err(e) => self.status_msg = Some(format!("Gagal membuat folder: {e}")),
        }
        cx.notify();
    }


    fn is_cut(&self, path: &Path) -> bool {
        matches!(&self.clipboard, Some((ClipMode::Cut, paths)) if paths.iter().any(|p| p == path))
    }

    fn entry_interactions(
        &self,
        el: Stateful<Div>,
        entry: &Entry,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let path = entry.path.clone();
        let path_r = entry.path.clone();
        let path_m = entry.path.clone();
        let path_d = entry.path.clone();
        let is_dir = entry.is_dir;
        let drop_target = entry.path.clone();
        let drop_target2 = entry.path.clone();
        el.on_click(cx.listener(move |this, event: &ClickEvent, _, cx| {
                this.click_entry(path.clone(), event.click_count(), event.modifiers(), cx);
            }))
            .on_mouse_down(MouseButton::Right, cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                if !this.selected.contains(&path_r) {
                    this.selected.clear();
                    this.selected.insert(path_r.clone());
                }
                this.menu = Some((event.position, true));
                this.menu_sub_open = false;
                cx.notify();
            }))
            .on_mouse_down(MouseButton::Middle, cx.listener(move |this, _, _, cx| {
                if is_dir {
                    this.new_tab(path_m.clone(), cx);
                }
            }))
            .on_drag(self.drag_paths_for(&path_d), |drag, _, _, cx| {
                cx.new(|_| drag.clone())
            })
            .external_drag_payload(|drag: &DraggedFiles, _, _| {
                Some(ExternalDragPayload::Files(FileDragPaths::new(drag.0.clone())))
            })
            .when(is_dir, |d| d
                .drag_over::<DraggedFiles>(|style, _, _, _| style.bg(primary_container()))
                .drag_over::<ExternalPaths>(|style, _, _, _| style.bg(primary_container()))
                .on_drop(cx.listener(move |this, drag: &DraggedFiles, _, cx| {
                    let paths: Vec<PathBuf> = drag.0.iter().map(|(p, _)| p.clone()).collect();
                    this.drop_into(drop_target.clone(), paths, false, cx);
                }))
                .on_drop(cx.listener(move |this, ext: &ExternalPaths, _, cx| {
                    this.drop_into(drop_target2.clone(), ext.paths().to_vec(), true, cx);
                })))
    }

    fn entry_tile(&self, entry: &Entry, tile_w: f32, cx: &mut Context<Self>) -> Stateful<Div> {
        let selected = self.selected.contains(&entry.path);
        let halo = if selected { rgb(theme().sel_bg) } else { rgb(theme().surface) };
        let thumb = self.thumbs.get(&entry.path).cloned();
        let el = div().id(SharedString::from(format!("tile-{}", entry.path.display())))
            .flex_none().w(px(tile_w)).h(px(100.))
            .flex().flex_col().items_center().justify_start().gap_1p5().px_1().py_2()
            .rounded(px(12.)).cursor_pointer()
            .border_1().border_color(rgba(0x00000000))
            .when(selected, |d| d.bg(sel_bg()).border_color(rgba((theme().accent << 8) | 0x4d)))
            .when(!selected, |d| d.hover(|s| s.bg(rgba((theme().sel_bg << 8) | 0x66))))
            .when(self.is_cut(&entry.path), |d| d.opacity(0.45))
            .child(match thumb {
                Some(t) => anim_fade_slide(
                    div().child(neo_image_thumbnail(PathBufSource(t.clone()), 44.)),
                    format!("thumb-{}", t.display()), 200, 0., 0.,
                ),
                None => entry_icon(entry, 44., halo),
            })
            .child(
                div().w_full().max_w(px((tile_w - 8.).max(72.))).text_center().max_h(px(34.)).overflow_hidden()
                    .text_size(px(13.)).line_height(px(16.))
                    .when(selected, |d| d.font_weight(FontWeight::SEMIBOLD)
                        .text_color(sel_text()))
                    .when(!selected, |d| d.text_color(on_surface()))
                    .child(smart_label(&entry.name, (((tile_w - 8.) / 6.9) as usize).clamp(12, 19))),
            );
        self.entry_interactions(el, entry, cx)
    }

    fn entry_row(&self, entry: &Entry, cx: &mut Context<Self>) -> Stateful<Div> {
        let selected = self.selected.contains(&entry.path);
        let halo = if selected { rgb(theme().sel_bg) } else { rgb(theme().surface) };
        let thumb = self.thumbs.get(&entry.path).cloned();
        let el = div().id(SharedString::from(format!("row-{}", entry.path.display())))
            .w_full().h(px(37.)).flex().items_center().gap_2().px_3()
            .cursor_pointer()
            .when(selected, |d| d.bg(sel_bg()))
            .when(!selected, |d| d.hover(|s| s.bg(container_low())))
            .when(self.is_cut(&entry.path), |d| d.opacity(0.45))
            .child(match thumb {
                Some(t) => anim_fade_slide(
                    div().child(neo_image_thumbnail(PathBufSource(t.clone()), 22.)),
                    format!("thumb-s-{}", t.display()), 200, 0., 0.,
                ),
                None => entry_icon(entry, 21., halo),
            })
            .child(div().flex_1().min_w_0().truncate().text_size(px(13.))
                .when(selected, |d| d.font_weight(FontWeight::SEMIBOLD)
                    .text_color(sel_text()))
                .when(!selected, |d| d.text_color(on_surface()))
                .child(entry.name.clone()))
            .child(div().flex_none().w(px(150.)).text_size(px(12.))
                .text_color(on_variant()).child(fmt_time(entry.modified)))
            .child(div().flex_none().w(px(100.)).text_right().text_size(px(12.))
                .text_color(on_variant())
                .child(if entry.is_dir { "—".into() } else { fmt_size(entry.size) }))
            .child(div().flex_none().w(px(118.)).pl_2().text_size(px(12.))
                .text_color(on_variant()).child(fmt_perm(entry.mode, entry.is_dir)))
            .child(div().flex_none().w(px(130.)).truncate().text_size(px(12.))
                .text_color(on_variant()).child(entry.kind));
        self.entry_interactions(el, entry, cx)
    }

    fn selected_entry(&self) -> Option<Entry> {
        let path = self.selected.iter().next()?;
        self.entries.iter().find(|e| &e.path == path).cloned()
    }
    fn render_sidebar(&mut self, cx: &mut Context<Self>) -> AnyElement {
    let home = home_dir();
    // ---------------------------------------------------------- sidebar
    let favorites: Vec<(String, IconName, PathBuf)> = [
        (user_name(), IconName::House, home.clone()),
        ("Terbaru".into(), IconName::Clock, home.join(".local/share/recently-used.xbel")),
        ("Desktop".into(), IconName::Monitor, home.join("Desktop")),
        ("Dokumen".into(), IconName::FileText, home.join("Documents")),
        ("Unduhan".into(), IconName::CircleArrowDown, home.join("Downloads")),
        ("Proyek".into(), IconName::Code, home.join("Projects")),
        ("Tempat Sampah".into(), IconName::Trash, trash_files_dir()),
    ].into_iter().filter(|(label, _, p)| label == "Terbaru" || p.is_dir()).collect();

    let sidebar = div()
        .flex_none().w(px(240.)).h_full()
        .flex().flex_col().gap_4().px_3().pt_4().pb_3()
        .bg(sidebar_bg()).border_r_1().border_color(outline())
        .child(
            div().id("sidebar-scroll").flex_1().min_h_0().overflow_y_scroll()
                .flex().flex_col().gap_3()
                .child(
                    div().flex().flex_col().gap_0p5()
                        .child(section_label("Favorit"))
                        .children(favorites.into_iter().map(|(label, ic, path)| {
                            let active = self.cwd == path;
                            let color = if label == "Tempat Sampah" { on_variant() } else { primary() };
                            let target = path.clone();
                            let drop_target = path.clone();
                            let drop_target2 = path.clone();
                            let is_recent = label == "Terbaru";
                            sidebar_item(format!("fav-{label}"), ic, label, if is_recent { self.recent_mode } else { active }, color)
                                .drag_over::<DraggedFiles>(|style, _, _, _| style.bg(primary_container()))
                                .drag_over::<ExternalPaths>(|style, _, _, _| style.bg(primary_container()))
                                .on_drop(cx.listener(move |this, drag: &DraggedFiles, _, cx| {
                                    let paths: Vec<PathBuf> = drag.0.iter().map(|(p, _)| p.clone()).collect();
                                    this.drop_into(drop_target.clone(), paths, false, cx);
                                }))
                                .on_drop(cx.listener(move |this, ext: &ExternalPaths, _, cx| {
                                    this.drop_into(drop_target2.clone(), ext.paths().to_vec(), true, cx);
                                }))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    if is_recent {
                                        this.recent_mode = true;
                                        this.query.clear();
                                        this.reload();
                                        cx.notify();
                                    } else {
                                        this.navigate(target.clone(), cx)
                                    }
                                }))
                        })),
                )
                .child({
                    // LOKASI = tree gaya Windows Explorer: This PC > folder khusus + drive,
                    // expand hanya subfolder; drive tampil kapasitas + progress saat aktif
                    type Row = (PathBuf, String, IconName, usize, bool, bool);
                    let mut rows: Vec<Row> = Vec::new();
                    fn walk(dir: &Path, depth: usize,
                            expanded: &HashSet<PathBuf>, show_hidden: bool,
                            out: &mut Vec<Row>) {
                        if depth > 6 || out.len() > 400 { return; }
                        let Ok(rd) = std::fs::read_dir(dir) else { return };
                        let mut items: Vec<(PathBuf, String)> = rd.flatten()
                            .filter_map(|i| {
                                let name = i.file_name().to_string_lossy().into_owned();
                                if !show_hidden && name.starts_with('.') { return None; }
                                if !i.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                                    return None;
                                }
                                Some((i.path(), name))
                            }).collect();
                        items.sort_by(|a, b| cmp_natural(&a.1, &b.1));
                        for (path, name) in items.into_iter().take(80) {
                            out.push((path.clone(), name, IconName::Folder, depth, true, false));
                            if expanded.contains(&path) {
                                walk(&path, depth + 1, expanded, show_hidden, out);
                            }
                        }
                    }
                    let this_pc = PathBuf::from("::this-pc");
                    rows.push((this_pc.clone(), "This PC".into(), IconName::Monitor, 0, false, false));
                    if self.tree_expanded.contains(&this_pc) {
                        let specials: [(&str, &str, IconName); 6] = [
                            ("Desktop", "Desktop", IconName::Monitor),
                            ("Documents", "Documents", IconName::FileText),
                            ("Downloads", "Downloads", IconName::CircleArrowDown),
                            ("Music", "Music", IconName::Music),
                            ("Pictures", "Pictures", IconName::Image),
                            ("Videos", "Videos", IconName::Film),
                        ];
                        for (dir_name, label, ic) in specials {
                            let path = home.join(dir_name);
                            if path.is_dir() {
                                rows.push((path.clone(), label.into(), ic, 1, true, false));
                                if self.tree_expanded.contains(&path) {
                                    walk(&path, 2, &self.tree_expanded,
                                         self.show_hidden, &mut rows);
                                }
                            }
                        }
                        for m in &self.mounts {
                            rows.push((m.path.clone(), m.label.clone(),
                                       if m.removable { IconName::Usb } else { IconName::HardDrive },
                                       1, true, m.removable));
                            if self.tree_expanded.contains(&m.path) {
                                walk(&m.path, 2, &self.tree_expanded,
                                     self.show_hidden, &mut rows);
                            }
                        }
                    }
                    div().flex().flex_col().gap_0p5()
                        .child(section_label("Lokasi"))
                        .children(rows.into_iter().map(|(path, name, ic, depth, navigable, removable)| {
                            let expanded = self.tree_expanded.contains(&path);
                            let active = navigable && self.cwd == path;
                            let disk = self.disks.iter()
                                .find(|(dp, _, _, _)| dp == &path).cloned();
                            let toggle_path = path.clone();
                            let click_path = path.clone();
                            let drop_target = path.clone();
                            let drop_target2 = path.clone();
                            let eject_path = path.clone();
                            div().flex().flex_col().gap_0p5()
                                .child(div().id(SharedString::from(format!("tree-{}", path.display())))
                                .flex().items_center().gap_1()
                                .pl(px(8. + depth as f32 * 14.)).pr_2().py_0p5()
                                .rounded(px(6.)).cursor_pointer()
                                .when(active, |d| d.bg(primary_container()))
                                .when(!active, |d| d.hover(|st| st.bg(container_low())))
                                .drag_over::<DraggedFiles>(|style, _, _, _| style.bg(primary_container()))
                                .drag_over::<ExternalPaths>(|style, _, _, _| style.bg(primary_container()))
                                .on_drop(cx.listener(move |this, drag: &DraggedFiles, _, cx| {
                                    if navigable {
                                        let paths: Vec<PathBuf> = drag.0.iter().map(|(p, _)| p.clone()).collect();
                                        this.drop_into(drop_target.clone(), paths, false, cx);
                                    }
                                }))
                                .on_drop(cx.listener(move |this, ext: &ExternalPaths, _, cx| {
                                    if navigable {
                                        this.drop_into(drop_target2.clone(), ext.paths().to_vec(), true, cx);
                                    }
                                }))
                                .child(
                                    div().id(SharedString::from(format!("tree-t-{}", path.display())))
                                        .size(px(16.)).flex().items_center().justify_center()
                                        .rounded(px(4.)).hover(|st| st.bg(container_high()))
                                        .child(icon(
                                            if expanded { IconName::ChevronDown }
                                            else { IconName::ChevronRight },
                                            12., on_variant()))
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            cx.stop_propagation();
                                            if !this.tree_expanded.remove(&toggle_path) {
                                                this.tree_expanded.insert(toggle_path.clone());
                                            }
                                            cx.notify();
                                        })))
                                .child(icon(ic, 14.,
                                    if depth == 0 { primary() } else { folder_blue() }))
                                .child(div().flex_1().min_w_0().truncate()
                                    .text_size(px(12.))
                                    .when(depth == 0, |d| d.font_weight(FontWeight::SEMIBOLD))
                                    .text_color(if active || depth == 0 {
                                        on_surface()
                                    } else { on_variant() })
                                    .child(name))
                                .children(disk.clone().map(|(_, total_b, used_b, avail_b)| {
                                    mono_text(
                                        if active && total_b > 0 {
                                            format!("{}%", (used_b as f64 * 100.0 / total_b as f64).round() as u64)
                                        } else {
                                            fmt_size(avail_b)
                                        }, 11., on_variant())
                                }))
                                .when(removable, |d| d.child(
                                    div().id(SharedString::from(format!("eject-{}", eject_path.display())))
                                        .p_0p5().rounded(px(4.)).cursor_pointer()
                                        .hover(|s| s.bg(container_high()))
                                        .child(icon(IconName::Eject, 13., on_variant()))
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            cx.stop_propagation();
                                            let out = std::process::Command::new("gio")
                                                .args(["mount", "-u"])
                                                .arg(&eject_path)
                                                .output();
                                            this.status_msg = Some(match out {
                                                Ok(o) if o.status.success() =>
                                                    format!("{} dikeluarkan", eject_path.display()),
                                                Ok(o) => format!("Gagal mengeluarkan: {}",
                                                    String::from_utf8_lossy(&o.stderr).trim()),
                                                Err(e) => format!("Gagal mengeluarkan: {e}"),
                                            });
                                            this.mounts = list_mounts();
                                            cx.notify();
                                        })),
                                ))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    if navigable {
                                        this.tree_expanded.insert(click_path.clone());
                                        this.navigate(click_path.clone(), cx);
                                    } else {
                                        if !this.tree_expanded.remove(&click_path) {
                                            this.tree_expanded.insert(click_path.clone());
                                        }
                                        cx.notify();
                                    }
                                })))
                                .children(if active { disk } else { None }.map(|(_, total_b, used_b, _avail_b)| {
                                    let frac = if total_b > 0 {
                                        used_b as f32 / total_b as f32
                                    } else { 0.0 };
                                    div().flex().flex_col().gap_0p5()
                                        .pl(px(8. + depth as f32 * 14. + 20.)).pr_2().pb_1()
                                        .child(div().w_full().h(px(4.)).rounded_full()
                                            .bg(container_high()).overflow_hidden()
                                            .child(div().h_full().rounded_full()
                                                .bg(if frac > 0.9 { rgb(0xff3b30).into() } else { primary() })
                                                .w(relative(frac.min(1.0)))))
                                }))
                        }))
                })
                .child(
                    div().flex().flex_col().gap_0p5()
                        .child(section_label("Disematkan"))
                        .children(self.bookmarks.clone().into_iter()
                            .filter(|path| !self.mounts.iter().any(|m| &m.path == path))
                            .map(|path| {
                            let label = path.file_name()
                                .map(|n| n.to_string_lossy().into_owned())
                                .unwrap_or_else(|| path.display().to_string());
                            let active = self.cwd == path;
                            let target = path.clone();
                            let drop_target = path.clone();
                            let drop_target2 = path.clone();
                            let remove_path = path.clone();
                            sidebar_item(format!("bm-{}", path.display()), IconName::Bookmark, label, active, primary())
                                .drag_over::<DraggedFiles>(|style, _, _, _| style.bg(primary_container()))
                                .drag_over::<ExternalPaths>(|style, _, _, _| style.bg(primary_container()))
                                .on_drop(cx.listener(move |this, drag: &DraggedFiles, _, cx| {
                                    let paths: Vec<PathBuf> = drag.0.iter().map(|(p, _)| p.clone()).collect();
                                    this.drop_into(drop_target.clone(), paths, false, cx);
                                }))
                                .on_drop(cx.listener(move |this, ext: &ExternalPaths, _, cx| {
                                    this.drop_into(drop_target2.clone(), ext.paths().to_vec(), true, cx);
                                }))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.navigate(target.clone(), cx)
                                }))
                                .child(
                                    div().id(SharedString::from(format!("bm-x-{}", remove_path.display())))
                                        .ml_auto().p_0p5().rounded(px(4.)).cursor_pointer()
                                        .hover(|s| s.bg(container_high()))
                                        .child(icon(IconName::X, 12., on_variant()))
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.remove_bookmark(&remove_path.clone(), cx);
                                        })),
                                )
                        }))
                        .when(self.bookmarks.iter().all(|path| self.mounts.iter().any(|m| &m.path == path)), |d| d.child(
                            div().px_2().py_1().text_size(px(12.)).text_color(on_variant())
                                .child("Ctrl+D untuk menyematkan"),
                        )),
                )
                .child(
                    div().flex().flex_col().gap_0p5()
                        .child(section_label("Tag"))
                        .children(NeoTag::ALL.into_iter().map(|tag| {
                            let label = tag.label();
                            let active = self.tag_filter.as_deref() == Some(label);
                            div().id(SharedString::from(format!("tag-{label}")))
                                .flex().items_center().gap_2p5().px_2().py_1().rounded(px(6.))
                                .cursor_pointer()
                                .when(active, |d| d.bg(container_high()))
                                .hover(|s| s.bg(rgba(0xe2e2e699)))
                                .child(div().size(px(10.)).rounded_full().bg(tag.dot_color()))
                                .child(div().text_size(px(13.))
                                    .text_color(if active { sel_text() } else { on_surface() })
                                    .when(active, |d| d.font_weight(FontWeight::SEMIBOLD))
                                    .child(label))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.tag_filter = Some(label.to_string());
                                    this.recent_mode = false;
                                    this.query.clear();
                                    this.reload();
                                    cx.notify();
                                }))
                        })),
                )
        );

    sidebar.into_any_element()
    }

    fn render_toolbar(&mut self, cx: &mut Context<Self>) -> AnyElement {
    let can_back = self.history_ix > 0;
    let can_fwd = self.history_ix + 1 < self.history.len();
    // ---------------------------------------------------------- toolbar
    let mut crumbs: Vec<(String, PathBuf)> = Vec::new();
    {
        let mut acc = PathBuf::new();
        for comp in self.cwd.components() {
            acc.push(comp.as_os_str());
            let label = comp.as_os_str().to_string_lossy().into_owned();
            if label == "/" || label == "\\" { continue; }
            crumbs.push((label.trim_end_matches('\\').to_string(), acc.clone()));
        }
        if crumbs.is_empty() {
            let label = self.mounts.iter().find(|m| m.path == self.cwd)
                .map(|m| m.label.clone()).unwrap_or_else(|| "/".into());
            crumbs.push((label, self.cwd.clone()));
        }
        if crumbs.len() > 5 {
            let tail = crumbs.split_off(crumbs.len() - 4);
            crumbs = vec![("…".into(), tail[0].1.parent()
                .map(|p| p.to_path_buf()).unwrap_or_else(|| tail[0].1.clone()))];
            crumbs.extend(tail);
        }
    }
    let divider = || div().w(px(1.)).h(px(16.)).bg(outline()).flex_none();
    let tool_btn = |id: &'static str, ic: IconName, active: bool| {
        div().id(id).size(px(32.)).rounded(px(6.))
            .flex().items_center().justify_center().cursor_pointer()
            .when(active, |d| d.bg(primary_container()))
            .hover(|s| s.bg(container_low()))
            .child(icon(ic, 17., if active { primary() } else { on_variant() }))
    };
    let seg = |id: &'static str, ic: IconName, label: &'static str, active: bool| {
        div().id(SharedString::from(format!("{id}-{active}")))
            .flex().items_center().gap_1p5().px_2p5().py_1().rounded(px(6.))
            .cursor_pointer()
            .when(active, |d| d.bg(card()).shadow_sm())
            .when(!active, |d| d.hover(|s| s.bg(container_high())))
            .child(icon(ic, 15., if active { on_surface() } else { on_variant() }))
            .child(div().text_size(px(12.))
                .text_color(if active { on_surface() } else { on_variant() })
                .child(label))
    };

    let breadcrumb: AnyElement = if self.editing_path {
        div().flex_1().min_w_0().child(Input::new(&self.path_input).appearance(false)).into_any_element()
    } else if self.recent_mode {
        div().flex_1().min_w_0().flex().items_center().gap_2().px_2()
            .child(icon(IconName::Clock, 15., on_variant()))
            .child(div().text_size(px(13.)).font_weight(FontWeight::SEMIBOLD)
                .text_color(on_surface()).child("Terbaru"))
            .into_any_element()
    } else if let Some(tag) = &self.tag_filter {
        div().flex_1().min_w_0().flex().items_center().gap_2().px_2()
            .child(icon(IconName::Tag, 15., on_variant()))
            .child(div().text_size(px(13.)).font_weight(FontWeight::SEMIBOLD)
                .text_color(on_surface()).child(format!("Tag: {tag}")))
            .into_any_element()
    } else {
        div().id("breadcrumb")
            .flex_1().min_w_0().flex().items_center().gap_1().px_2p5().py_1p5()
            .rounded(px(8.)).overflow_hidden().cursor_text()
            .bg(card()).border_1().border_color(outline())
            .child(icon(IconName::House, 14., on_variant()))
            .children(crumbs.into_iter().enumerate().map(|(i, (label, path))| {
                let last = path == self.cwd;
                let dd_path = path.clone();
                div().flex().items_center().gap_1()
                    .when(i > 0, |d| d.child(icon(IconName::ChevronRight, 12., on_variant())))
                    .child(
                        div().id(SharedString::from(format!("crumb-{i}")))
                            .px_1p5().py_0p5().rounded(px(4.)).cursor_pointer()
                            .hover(|s| s.bg(container_high()))
                            .text_size(px(13.))
                            .when(last, |d| d.font_weight(FontWeight::SEMIBOLD)
                                .text_color(on_surface()))
                            .when(!last, |d| d.text_color(on_variant()))
                            .child(label)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                cx.stop_propagation();
                                this.navigate(path.clone(), cx);
                            })),
                    )
                    .child(
                        div().id(SharedString::from(format!("crumb-dd-{i}")))
                            .p_0p5().rounded(px(4.)).cursor_pointer()
                            .hover(|s| s.bg(container_high()))
                            .child(icon(IconName::ChevronDown, 11., on_variant()))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                cx.stop_propagation();
                                this.crumb_menu = if this.crumb_menu.as_ref() == Some(&dd_path) {
                                    None
                                } else {
                                    Some(dd_path.clone())
                                };
                                cx.notify();
                            })),
                    )
            }))
            .on_click(cx.listener(|this, _, window, cx| {
                this.editing_path = true;
                let cwd = this.cwd.display().to_string();
                this.path_input.update(cx, |state, cx| {
                    state.set_value(cwd, window, cx);
                    state.focus(window, cx);
                });
                cx.notify();
            }))
            .into_any_element()
    };

    let toolbar = div()
        .flex_none().h(px(52.)).flex().items_center().justify_between().gap_2().px_4()
        .bg(sidebar_bg()).border_b_1().border_color(outline())
        .child(tool_btn("settings-btn", IconName::Settings, self.settings_open)
            .on_click(cx.listener(|this, _, _, cx| {
                this.settings_open = !this.settings_open;
                cx.notify();
            })))
        .child(
            div().id("toggle-sidebar").size(px(32.)).rounded(px(6.))
                .flex().items_center().justify_center().cursor_pointer()
                .when(self.show_sidebar, |d| d.bg(sel_bg()))
                .hover(|st| st.bg(container_low()))
                .child(
                    div().w(px(17.)).h(px(15.)).rounded(px(3.))
                        .border_2()
                        .border_color(if self.show_sidebar { primary() } else { on_variant() })
                        .flex()
                        .child(div().w(px(5.)).h_full()
                            .bg(if self.show_sidebar { primary() } else { on_variant() })),
                )
                .on_click(cx.listener(|this, _, _, cx| this.toggle_sidebar(cx))),
        )
        .child(divider())
        .child(
            div().id("nav-back").size(px(28.)).rounded(px(6.))
                .flex().items_center().justify_center()
                .when(can_back, |d| d.cursor_pointer().hover(|s| s.bg(container_low())))
                .child(icon(IconName::ChevronLeft, 18.,
                    if can_back { on_surface() } else { rgba(0x51515455).into() }))
                .on_click(cx.listener(|this, _, _, cx| this.go_history(-1, cx))),
        )
        .child(
            div().id("nav-fwd").size(px(28.)).rounded(px(6.))
                .flex().items_center().justify_center()
                .when(can_fwd, |d| d.cursor_pointer().hover(|s| s.bg(container_low())))
                .child(icon(IconName::ChevronRight, 18.,
                    if can_fwd { on_surface() } else { rgba(0x51515455).into() }))
                .on_click(cx.listener(|this, _, _, cx| this.go_history(1, cx))),
        )
        .child(anim_fade_slide(
            div().flex_1().min_w_0().flex().child(breadcrumb),
            format!("crumb-{}-{}-{}", self.cwd.display(), self.recent_mode,
                self.tag_filter.clone().unwrap_or_default()),
            200, 8., 0.,
        ))
        .child(divider())
        .child(
            div().flex().items_center().gap_0p5().p_0p5().rounded(px(8.))
                .bg(container_low())
                .child(seg("view-grid", IconName::LayoutGrid, "Ikon", self.view == ViewMode::Grid)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.view = ViewMode::Grid; cx.notify();
                    })))
                .child(seg("view-list", IconName::List, "Daftar", self.view == ViewMode::List)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.view = ViewMode::List; cx.notify();
                    }))),
        )
        .child(
            div().id("sort-btn")
                .flex().items_center().gap_1p5().px_2p5().py_1p5().rounded(px(6.))
                .cursor_pointer().hover(|s| s.bg(container_low()))
                .bg(card()).border_1().border_color(outline())
                .child(icon(IconName::ArrowUpDown, 14., on_variant()))
                .child(div().text_size(px(12.)).text_color(on_surface())
                    .child(self.sort.label()))
                .child(icon(
                    if self.sort_desc { IconName::ArrowDown } else { IconName::ArrowUp },
                    12., on_variant()))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.sort_menu_open = !this.sort_menu_open;
                    cx.notify();
                })),
        )
        .child(
            div().w(px(230.)).h(px(32.)).flex_none().flex().items_center().gap_1()
                .px_2().rounded(px(8.)).bg(card())
                .border_1().border_color(outline())
                .child(icon(IconName::Search, 15., on_variant()))
                .child(div().flex_1().min_w_0().child(Input::new(&self.search).appearance(false)))
                .child(
                    div().id("recursive-toggle").size(px(24.)).rounded(px(5.))
                        .flex().items_center().justify_center().cursor_pointer()
                        .when(self.recursive, |d| d.bg(primary_container()))
                        .hover(|s| s.bg(sidebar_bg()))
                        .child(icon(IconName::FolderSearch, 15.,
                            if self.recursive { primary() } else { on_variant() }))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.recursive = !this.recursive;
                            this.status_msg = Some(if this.recursive {
                                "Cari di subfolder aktif".into()
                            } else {
                                "Pencarian hanya folder ini".into()
                            });
                            this.on_query_changed(cx);
                        })),
                ),
        );

    toolbar.into_any_element()
    }

    fn render_body(&mut self, tile_w: f32, cx: &mut Context<Self>) -> AnyElement {
    // ------------------------------------------------------------- body
    let body: AnyElement = if let Some(err) = &self.error {
        div().flex_1().flex().items_center().justify_center().p_6()
            .text_size(px(13.)).text_color(on_variant()).child(err.clone())
            .into_any_element()
    } else if self.visible.is_empty() {
        div().flex_1().flex().items_center().justify_center().p_6()
            .text_size(px(13.)).text_color(on_variant())
            .child(if self.query.is_empty() {
                "Folder kosong".to_string()
            } else {
                format!("Tidak ada hasil untuk \"{}\"", self.query)
            })
            .into_any_element()
    } else if self.view == ViewMode::Grid {
        let cols = self.grid_cols.max(1);
        v_virtual_list(
            cx.entity(), "grid", self.grid_sizes.clone(),
            move |this, range, _window, cx| {
                range.map(|row| {
                    let start = row * cols;
                    let end = (start + cols).min(this.visible.len());
                    div().w_full().h(px(104.)).px_2()
                        .flex().items_start().gap_1()
                        .children((start..end).map(|vi| {
                            let entry = this.entries[this.visible[vi]].clone();
                            this.entry_tile(&entry, tile_w, cx)
                        }))
                }).collect()
            },
        )
        .track_scroll(&self.grid_scroll)
        .flex_1().min_h_0().pt_3().pb_4()
        .into_any_element()
    } else {
        div().flex_1().min_h_0().flex().flex_col()
            .child(
                {
                    let header = |id: &'static str, label: &'static str,
                                  mode: SortMode, w: Option<f32>, right: bool,
                                  cx: &mut Context<Self>| {
                        let active = self.sort == mode;
                        div().id(id).flex_none()
                            .when_some(w, |d, w| d.w(px(w)))
                            .when(w.is_none(), |d| d.flex_1().min_w_0())
                            .flex().items_center().gap_1().cursor_pointer()
                            .when(right, |d| d.justify_end())
                            .hover(|st| st.text_color(primary()))
                            .child(div().text_size(px(11.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(if active { primary() } else { on_variant() })
                                .child(label))
                            .when(active, |d| d.child(icon(
                                if self.sort_desc { IconName::ArrowDown } else { IconName::ArrowUp },
                                11., primary())))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if this.sort == mode {
                                    this.sort_desc = !this.sort_desc;
                                } else {
                                    this.sort = mode;
                                    this.sort_desc = matches!(mode,
                                        SortMode::Date | SortMode::Created | SortMode::Size);
                                }
                                this.refresh_visible();
                                this.persist_settings();
                                cx.notify();
                            }))
                    };
                    div().flex_none().flex().items_center().gap_2().px_3().py_2()
                        .border_b_1().border_color(rgba(0xd2d2d7cc))
                        .child(div().w(px(21.)).flex_none())
                        .child(header("hdr-name", "Nama", SortMode::Name, None, false, cx))
                        .child(header("hdr-date", "Tanggal Diubah", SortMode::Date, Some(150.), false, cx))
                        .child(header("hdr-size", "Ukuran", SortMode::Size, Some(100.), true, cx))
                        .child(div().flex_none().w(px(118.)).pl_2().text_size(px(11.))
                            .font_weight(FontWeight::SEMIBOLD).text_color(on_variant())
                            .child("Izin"))
                        .child(header("hdr-kind", "Jenis", SortMode::Kind, Some(130.), false, cx))
                })
            .child(
                v_virtual_list(
                    cx.entity(), "list", self.item_sizes.clone(),
                    |this, range, _window, cx| {
                        range.map(|vi| {
                            let entry = this.entries[this.visible[vi]].clone();
                            this.entry_row(&entry, cx)
                        }).collect()
                    },
                )
                .track_scroll(&self.scroll)
                .flex_1().min_h_0(),
            )
            .into_any_element()
    };

    let chips = div().flex_none().flex().items_center().gap_1p5().px_3().py_2()
        .children([None, Some("Gambar"), Some("Video"), Some("Audio"),
                   Some("Dokumen"), Some("Arsip"), Some("Kode"), Some("Folder")]
            .into_iter().map(|cat| {
                let active = self.category_filter == cat;
                div().id(SharedString::from(format!("chip-{}", cat.unwrap_or("Semua"))))
                    .px_2p5().py_1().rounded_full().cursor_pointer()
                    .when(active, |d| d.bg(primary()))
                    .when(!active, |d| d.bg(card()).border_1().border_color(outline())
                        .hover(|st| st.bg(container_low())))
                    .text_size(px(11.))
                    .when(active, |d| d.font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(0xffffff)))
                    .when(!active, |d| d.text_color(on_variant()))
                    .child(cat.unwrap_or("Semua"))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.category_filter = cat;
                        this.refresh_visible();
                        cx.notify();
                    }))
            }))
        .child(div().ml_auto().child(mono_text(
            format!("{} item", self.visible.len()), 12., on_variant())));
    div().flex_1().min_h_0().flex().flex_col().child(chips).child(body)
        .into_any_element()
    }

    fn render_inspector(&mut self, cx: &mut Context<Self>) -> AnyElement {
    let home = home_dir();
    let total = self.visible.len();
    let sel = self.selected_entry();
    if let Some(entry) = &sel {
        if entry.is_dir && self.props_size_for.as_ref() != Some(&entry.path) {
            self.props_size_for = Some(entry.path.clone());
            self.props_size = None;
            let path = entry.path.clone();
            cx.spawn(async move |this, cx| {
                let size = cx.background_spawn(async move { dir_size(&path) }).await;
                let _ = this.update(cx, |neo, cx| {
                    neo.props_size = Some(size);
                    cx.notify();
                });
            }).detach();
        }
    }
    let shown = sel.clone().or_else(|| entry_of(self.cwd.clone()));
    let tab = self.inspector_tab;
    let tabs = div().flex_none().flex().gap_0p5().p_0p5().rounded(px(8.)).bg(container_low())
        .children([(0u8, "Info"), (1, "AI & Disk"), (2, "Izin")].into_iter().map(|(ix, label)| {
            let active = tab == ix;
            div().id(SharedString::from(format!("insp-tab-{ix}")))
                .flex_1().flex().items_center().justify_center().py_1p5()
                .rounded(px(6.)).cursor_pointer()
                .when(active, |d| d.bg(card()).shadow_sm())
                .when(!active, |d| d.hover(|s| s.bg(container_high())))
                .text_size(px(12.))
                .when(active, |d| d.font_weight(FontWeight::SEMIBOLD).text_color(on_surface()))
                .when(!active, |d| d.text_color(on_variant()))
                .child(label)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.inspector_tab = ix;
                    cx.notify();
                }))
        }));

    let content: AnyElement = match (tab, shown.as_ref()) {
        (1, _) => {
            let (used_b, avail_b, total_b) = self.disk.as_ref()
                .map(|(_, t, u, a)| (*u, *a, *t)).unwrap_or((0, 0, 0));
            let frac = if total_b > 0 { used_b as f32 / total_b as f32 } else { 0.0 };
            div().flex().flex_col().gap_3()
                .child(div().p_3().rounded(px(10.)).bg(card())
                    .border_1().border_color(outline())
                    .flex().flex_col().gap_2()
                    .child(section_label("Penyimpanan"))
                    .child(div().w_full().h(px(6.)).rounded_full().bg(container_high())
                        .overflow_hidden()
                        .child(div().h_full().rounded_full().bg(primary())
                            .w(relative(frac.min(1.0)))))
                    .child(mono_text(format!("{} terpakai • {} bebas",
                        fmt_size(used_b), fmt_size(avail_b)), 12., on_variant())))
                .child(div().id("insp-ai2")
                    .flex().items_center().justify_center().gap_2()
                    .px_3().py_2p5().rounded(px(8.)).cursor_pointer()
                    .bg(primary()).hover(|s| s.bg(rgb(0x004999)))
                    .child(icon(IconName::Zap, 15., rgb(0xffffff).into()))
                    .child(div().text_size(px(12.)).font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(0xffffff)).child("Tanya AI"))
                    .on_click(cx.listener(|this, _, _, cx| this.run_ai(cx))))
                .child(div().id("insp-analyzer2")
                    .flex().items_center().justify_center().gap_2()
                    .px_3().py_2p5().rounded(px(8.)).cursor_pointer()
                    .bg(card()).border_1().border_color(outline())
                    .hover(|s| s.bg(container_low()))
                    .child(icon(IconName::HardDrive, 15., on_surface()))
                    .child(div().text_size(px(12.)).font_weight(FontWeight::MEDIUM)
                        .text_color(on_surface()).child("Analisis Disk"))
                    .on_click(cx.listener(|this, _, _, cx| this.open_disk_analyzer(cx))))
                .children(self.ai_result.clone().map(|r| {
                    div().p_3().rounded(px(10.)).bg(card())
                        .border_1().border_color(outline())
                        .text_size(px(12.)).text_color(on_variant())
                        .child(r.chars().take(600).collect::<String>())
                }))
                .into_any_element()
        }
        (2, Some(entry)) => {
            let mode = entry.mode;
            let summary = |shift: u32| -> String {
                if mode == 0 { return "Tidak tersedia".into(); }
                let bits = (mode >> shift) & 0o7;
                let mut parts = Vec::new();
                if bits & 0o4 != 0 { parts.push("Baca"); }
                if bits & 0o2 != 0 { parts.push("Tulis"); }
                if bits & 0o1 != 0 { parts.push("Eksekusi"); }
                if parts.is_empty() { "—".into() } else { parts.join(", ") }
            };
            div().flex().flex_col().gap_3()
                .child(div().rounded(px(10.)).bg(card())
                    .border_1().border_color(outline()).overflow_hidden()
                    .flex().flex_col()
                    .child(info_row("Pemilik", summary(6)))
                    .child(div().h(px(1.)).bg(outline()))
                    .child(info_row("Grup", summary(3)))
                    .child(div().h(px(1.)).bg(outline()))
                    .child(info_row("Lainnya", summary(0))))
                .when(mode != 0, |d| d.child(
                    div().p_3().rounded(px(10.)).bg(card())
                        .border_1().border_color(outline())
                        .child(mono_text(format!("{} ({:04o})",
                            fmt_perm(mode, entry.is_dir), mode & 0o7777),
                            12., on_surface()))))
                .when(mode == 0, |d| d.child(
                    div().text_size(px(12.)).text_color(on_variant())
                        .child("Izin POSIX tidak tersedia di platform ini.")))
                .into_any_element()
        }
        (_, Some(entry)) => {
            let thumb = self.thumbs.get(&entry.path).cloned();
            let hero_path = entry.path.display().to_string();
        let hero_name = entry.name.clone();
            let kind = if entry.is_dir && entry.path == home {
                "Direktori Pengguna".to_string()
            } else if entry.is_dir {
                match self.props_size {
                    Some((_, count)) if sel.is_some()
                        && self.props_size_for.as_ref() == Some(&entry.path) =>
                        format!("Folder • {count} item"),
                    _ if sel.is_none() => format!("Folder • {total} item"),
                    _ => "Folder".to_string(),
                }
            } else {
                format!("{} • {}", entry.kind, fmt_size(entry.size))
            };
            let ai_label = if entry.is_dir {
                "Tanya AI tentang folder ini"
            } else { "Tanya AI tentang berkas ini" };
            div().flex().flex_col().gap_3()
                .child(div().p_3().rounded(px(10.)).bg(card())
                    .border_1().border_color(outline())
                    .flex().items_center().gap_3()
                    .child(div().size(px(44.)).flex_none().rounded(px(8.)).bg(sel_bg())
                        .flex().items_center().justify_center()
                        .child(match thumb {
                            Some(t) => neo_image_thumbnail(PathBufSource(t), 36.)
                                .into_any_element(),
                            None => entry_icon(entry, 34., rgb(theme().sel_bg)),
                        }))
                    .child(div().flex_1().min_w_0().flex().flex_col().gap_0p5()
                        .child(div().truncate().text_size(px(13.))
                            .font_weight(FontWeight::SEMIBOLD).text_color(on_surface())
                            .child(hero_name))
                        .child(div().truncate().text_size(px(11.)).text_color(on_variant()).child(hero_path))
                        .child(div().truncate().text_size(px(12.))
                            .text_color(on_variant()).child(kind))))
                .child(div().flex().gap_2()
                    .child(div().id("insp-terminal").flex_1()
                        .flex().flex_col().items_center().justify_center().gap_1()
                        .py_2().rounded(px(8.)).cursor_pointer()
                        .bg(card()).border_1().border_color(outline())
                        .hover(|s| s.bg(container_low()))
                        .child(icon(IconName::Terminal, 16., on_surface()))
                        .child(div().text_size(px(11.)).text_color(on_surface())
                            .child("Terminal"))
                        .on_click(cx.listener(|this, _, _, _cx| {
                            let dir = this.selected_entry()
                                .filter(|e| e.is_dir).map(|e| e.path)
                                .unwrap_or_else(|| this.cwd.clone());
                            open_terminal(&dir);
                        })))
                    .child(div().id("insp-copy-path").flex_1()
                        .flex().flex_col().items_center().justify_center().gap_1()
                        .py_2().rounded(px(8.)).cursor_pointer()
                        .bg(card()).border_1().border_color(outline())
                        .hover(|s| s.bg(container_low()))
                        .child(icon(IconName::Link, 16., on_surface()))
                        .child(div().text_size(px(11.)).text_color(on_surface())
                            .child(if self.copied_feedback { "Tersalin" } else { "Salin" }))
                        .on_click(cx.listener(|this, _, _, cx| {
                            let path = this.selected_entry()
                                .map(|e| e.path)
                                .unwrap_or_else(|| this.cwd.clone());
                            cx.write_to_clipboard(ClipboardItem::new_string(
                                path.display().to_string()));
                            this.status_msg =
                                Some(format!("Jalur {} disalin.", path.display()));
                            this.copied_feedback = true;
                            cx.notify();
                            cx.spawn(async move |this, cx| {
                                cx.background_spawn(async {
                                    std::thread::sleep(
                                        std::time::Duration::from_millis(1500));
                                }).await;
                                let _ = this.update(cx, |neo, cx| {
                                    neo.copied_feedback = false;
                                    cx.notify();
                                });
                            }).detach();
                        })))
                    .child(div().id("insp-analyzer").flex_1()
                        .flex().flex_col().items_center().justify_center().gap_1()
                        .py_2().rounded(px(8.)).cursor_pointer()
                        .bg(card()).border_1().border_color(outline())
                        .hover(|s| s.bg(container_low()))
                        .child(icon(IconName::HardDrive, 16., on_surface()))
                        .child(div().text_size(px(11.)).text_color(on_surface())
                            .child("Analisis"))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.open_disk_analyzer(cx)
                        }))))
                .child(div().id("insp-ai")
                    .flex().items_center().justify_center().gap_2()
                    .px_3().py_2p5().rounded(px(8.)).cursor_pointer()
                    .bg(primary()).hover(|s| s.bg(rgb(0x004999)))
                    .child(icon(IconName::Zap, 15., rgb(0xffffff).into()))
                    .child(div().text_size(px(12.)).font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(0xffffff)).child(ai_label))
                    .on_click(cx.listener(|this, _, _, cx| this.run_ai(cx))))
                .child(div().rounded(px(10.)).bg(card())
                    .border_1().border_color(outline()).overflow_hidden()
                    .flex().flex_col()
                    .child(info_row("Diubah", fmt_time(entry.modified)))
                    .child(div().h(px(1.)).bg(outline()))
                    .child(div().flex().items_center().justify_between().gap_2().px_3().py_2()
                        .child(div().text_size(px(12.)).text_color(on_variant())
                            .child("Izin POSIX"))
                        .child(mono_text(
                            if entry.mode != 0 {
                                format!("{} ({:04o})",
                                    fmt_perm(entry.mode, entry.is_dir),
                                    entry.mode & 0o7777)
                            } else { "—".into() }, 12., on_surface())))
                    .child(div().h(px(1.)).bg(outline()))
                    .child(div().flex().items_center().justify_between().gap_2().px_3().py_2()
                        .child(div().text_size(px(12.)).text_color(on_variant())
                            .child("Pemilik"))
                        .child(mono_text(owner_of(&entry.path), 12., on_surface())))
                    .children(if entry.is_symlink {
                        let target = std::fs::read_link(&entry.path)
                            .map(|t| t.display().to_string())
                            .unwrap_or_else(|_| "—".into());
                        vec![
                            div().h(px(1.)).bg(outline()),
                            info_row("Target", target),
                        ]
                    } else { Vec::new() })
                    .children(if entry.is_dir && sel.is_some() {
                        vec![
                            div().h(px(1.)).bg(outline()),
                            info_row("Isi", match self.props_size {
                                Some((bytes, count)) =>
                                    format!("{count} item • {}", fmt_size(bytes)),
                                None => "Menghitung…".into(),
                            }),
                        ]
                    } else { Vec::new() }))
                .child(div().flex().flex_wrap().gap_1p5()
                    .children(NeoTag::ALL.into_iter().map(|tag| {
                        let label = tag.label();
                        let target = sel.as_ref().map(|e| e.path.clone())
                            .unwrap_or_else(|| self.cwd.clone());
                        let active = self.tags.get(&target)
                            .map(|t| t == label).unwrap_or(false);
                        div().id(SharedString::from(format!("insp-tag-{label}")))
                            .cursor_pointer()
                            .child(neo_tag_chip(tag, active))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if this.tags.get(&target)
                                    .map(|t| t == label).unwrap_or(false) {
                                    this.tags.remove(&target);
                                } else {
                                    this.tags.insert(target.clone(), label.to_string());
                                }
                                save_tags(&this.tags);
                                cx.notify();
                            }))
                    })))
                .into_any_element()
        }
        _ => div().text_size(px(12.)).text_color(on_variant())
            .child("Tidak ada item.").into_any_element(),
    };

    div()
        .flex_none().w(px(288.)).h_full()
        .bg(sidebar_bg()).border_l_1().border_color(outline())
        .child(
            div().id("inspector-scroll").size_full().overflow_y_scroll()
                .flex().flex_col().gap_3().p_3()
                .child(tabs)
                .child(content),
        )
        .into_any_element()
    }

    fn render_picker_bar(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let (hint, label, enabled) = if self.picker_dir {
            let target = self.selected_entry().filter(|e| e.is_dir)
                .map(|e| e.path).unwrap_or_else(|| self.cwd.clone());
            (format!("Folder terpilih: {}", target.display()), "Pilih Folder Ini", true)
        } else if self.picker_save {
            ("Pilih folder tujuan, isi nama berkas, lalu Simpan".to_string(), "Simpan", true)
        } else {
            let n = self.selected_paths().iter().filter(|p| !p.is_dir()).count();
            (if n > 0 { format!("{n} berkas terpilih") }
             else { "Klik berkas untuk memilih, klik ganda untuk langsung memilih".to_string() },
             "Pilih", n > 0)
        };
        div().flex_none().h(px(52.)).flex().items_center().gap_3().px_4()
            .bg(sidebar_bg()).border_t_1().border_color(outline())
            .child(div().flex_1().min_w_0().truncate().text_size(px(13.))
                .text_color(on_surface()).child(hint))
            .when(self.picker_save, |d| d.child(
                div().w(px(240.)).h(px(34.)).flex().items_center().px_3()
                    .rounded(px(8.)).bg(surface()).border_1().border_color(outline())
                    .child(div().flex_1().min_w_0()
                        .child(Input::new(&self.save_name_input).appearance(false))),
            ))
            .child(
                div().id("picker-cancel").flex_none().px_4().py_2().rounded(px(8.))
                    .border_1().border_color(outline()).text_size(px(13.))
                    .text_color(on_surface()).cursor_pointer()
                    .hover(|s| s.bg(container_high()))
                    .on_click(|_, _, _| std::process::exit(0))
                    .child("Batal"),
            )
            .child(
                div().id("picker-confirm").flex_none().px_5().py_2().rounded(px(8.))
                    .bg(if enabled { primary() } else { container_high() })
                    .text_size(px(13.)).font_weight(FontWeight::SEMIBOLD)
                    .text_color(if enabled { rgb(0xffffff).into() } else { on_variant() })
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| this.picker_confirm(cx)))
                    .child(label),
            )
            .into_any_element()
    }

    fn render_footer(&self) -> AnyElement {
    let total = self.visible.len();
    let avail = self.disk.as_ref().map(|(_, _, _, a)| fmt_size(*a)).unwrap_or_else(|| "—".into());
    let used = self.disk.as_ref().map(|(_, _, u, _)| fmt_size(*u)).unwrap_or_else(|| "—".into());
    // ----------------------------------------------------------- footer
    let footer = div()
        .flex_none().h(px(28.)).flex().items_center().justify_between().gap_2().px_4()
        .bg(sidebar_bg()).border_t_1().border_color(outline())
        .child(div().flex_none().text_size(px(12.)).text_color(on_variant()).child(
            if let Some(msg) = &self.status_msg {
                msg.clone()
            } else if let Some(busy) = &self.busy {
                busy.clone()
            } else if !self.selected.is_empty() {
                let bytes: u64 = self.entries.iter()
                    .filter(|e| self.selected.contains(&e.path) && !e.is_dir)
                    .map(|e| e.size).sum();
                if bytes > 0 {
                    format!("{} dipilih ({}) dari {total} item", self.selected.len(), fmt_size(bytes))
                } else {
                    format!("{} dipilih dari {total} item", self.selected.len())
                }
            } else {
                format!("{total} item  •  {}", self.cwd.display())
            },
        ))
        .child(
            div().flex_none().flex().items_center().gap_2()
                .child(div().w(px(72.)).h(px(4.)).rounded_full().bg(container_high())
                    .overflow_hidden()
                    .child(div().h_full().rounded_full().bg(primary()).w(relative(
                        self.disk.as_ref()
                            .map(|(_, total_b, used_b, _)| {
                                if *total_b > 0 { *used_b as f32 / *total_b as f32 } else { 0.0 }
                            })
                            .unwrap_or(0.0),
                    ))))
                .child(mono_text(format!("{used} terpakai • {avail} tersedia"), 12., on_variant())),
        );

    footer.into_any_element()
    }

    fn render_tab_bar(&mut self, cx: &mut Context<Self>) -> AnyElement {
    // ---------------------------------------------------------- tab bar
    let tab_labels: Vec<String> = self.tabs.iter().enumerate().map(|(ix, tab)| {
        let cwd = if ix == self.active_tab { &self.cwd } else { &tab.cwd };
        if cwd == &home_dir() {
            user_name()
        } else {
            cwd.file_name().map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| "/".into())
        }
    }).collect();
    let tab_bar = div()
        .flex_none().flex().items_center().gap_1().px_3().py_1p5()
        .bg(sidebar_bg()).border_b_1().border_color(outline())
        .children(tab_labels.into_iter().enumerate().map(|(ix, label)| {
            let active = ix == self.active_tab;
            div().id(SharedString::from(format!("tab-{ix}")))
                .flex().items_center().gap_1p5().px_2p5().py_1().rounded(px(6.))
                .cursor_pointer()
                .when(active, |d| d.bg(card()).shadow_sm())
                .when(!active, |d| d.hover(|s| s.bg(container_high())))
                .child(icon(IconName::Folder, 14., if active { folder_blue() } else { on_variant() }))
                .child(div().max_w(px(140.)).truncate().text_size(px(12.))
                    .when(active, |d| d.font_weight(FontWeight::SEMIBOLD).text_color(on_surface()))
                    .when(!active, |d| d.text_color(on_variant()))
                    .child(label))
                .when(self.tabs.len() > 1, |d| d.child(
                    div().id(SharedString::from(format!("tab-x-{ix}")))
                        .p_0p5().rounded(px(4.)).cursor_pointer()
                        .hover(|s| s.bg(container_high()))
                        .child(icon(IconName::X, 11., on_variant()))
                        .on_click(cx.listener(move |this, _, _, cx| this.close_tab(ix, cx))),
                ))
                .on_click(cx.listener(move |this, _, _, cx| this.switch_tab(ix, cx)))
        }))
        .child(
            div().id("tab-new").size(px(24.)).rounded(px(6.))
                .flex().items_center().justify_center().cursor_pointer()
                .hover(|s| s.bg(container_high()))
                .child(icon(IconName::Plus, 15., on_variant()))
                .on_click(cx.listener(|this, _, _, cx| {
                    let path = this.cwd.clone();
                    this.new_tab(path, cx);
                })),
        );

    tab_bar.into_any_element()
    }

    fn overlay_menu(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
    let win_w = f32::from(window.bounds().size.width);
    let win_h = f32::from(window.bounds().size.height);
    let mut overlays: Vec<AnyElement> = Vec::new();
    if let Some((pos, on_item)) = self.menu {
        let has_sel = !self.selected.is_empty();
        let sel_entry = self.selected_entry();
        let sel_is_file = sel_entry.as_ref().map(|e| !e.is_dir).unwrap_or(false);
        let sel_is_archive = sel_entry.as_ref()
            .map(|e| !e.is_dir && is_archive(&e.path)).unwrap_or(false);
        let can_paste = self.clipboard.is_some();
        type MenuItem = (MenuAction, String, IconName, &'static str, bool);
        let mut items: Vec<MenuItem> = Vec::new();
        let mut more: Vec<MenuItem> = Vec::new();
        if on_item && has_sel {
            items.push((MenuAction::Open, "Buka".into(), IconName::FolderOpen, "Enter", false));
            items.push((MenuAction::OpenNewTab, "Buka di Tab Baru".into(), IconName::SquarePlus, "Ctrl+T", false));
            items.push((MenuAction::Copy, "Salin".into(), IconName::Copy, "Ctrl+C", false));
            items.push((MenuAction::Cut, "Potong".into(), IconName::Scissors, "Ctrl+X", false));
            items.push((MenuAction::Paste, "Tempel".into(), IconName::ClipboardPaste, "Ctrl+V", !can_paste));
            items.push((MenuAction::Rename, "Ganti Nama".into(), IconName::Pencil, "F2", false));
            items.push((MenuAction::Trash, "Pindahkan ke Sampah".into(), IconName::Trash, "Del", false));
            if sel_is_file {
                more.push((MenuAction::OpenWith, "Buka Dengan…".into(), IconName::AppWindow, "", false));
            }
            if sel_is_archive {
                more.push((MenuAction::Extract, "Ekstrak di Sini".into(), IconName::PackageOpen, "", false));
            }
            more.push((MenuAction::AddBookmark, "Sematkan Folder".into(), IconName::Bookmark, "Ctrl+D", false));
            more.push((MenuAction::OpenTerminal, "Buka di Terminal".into(), IconName::Terminal, "", false));
            more.push((MenuAction::CopyPath, "Salin Jalur".into(), IconName::Link, "", false));
            more.push((MenuAction::CompressZip, "Kompres ke ZIP".into(), IconName::Archive, "", false));
            more.push((MenuAction::CompressTarGz, "Kompres ke tar.gz".into(), IconName::Archive, "", false));
            more.push((MenuAction::QuickLook, "Pratinjau Cepat".into(), IconName::Eye, "Space", false));
            for (ix, app) in self.browsers.iter().enumerate() {
                more.push((MenuAction::OpenBrowser(ix),
                    format!("Buka di {}", app.name), IconName::Globe, "", false));
            }
            more.push((MenuAction::Duplicate, "Duplikat".into(), IconName::CopyPlus, "", false));
            more.push((MenuAction::MakeSymlink, "Buat Tautan Simbolik".into(), IconName::Link2, "", false));
            if self.selected.len() > 1 {
                more.push((MenuAction::BulkRename, "Ganti Nama Massal…".into(), IconName::PencilRuler, "", false));
            }
            more.push((MenuAction::CopyUri, "Salin URI file://".into(), IconName::Link, "", false));
            more.push((MenuAction::CopyName, "Salin Nama".into(), IconName::Type, "", false));
            if sel_is_file {
                more.push((MenuAction::Checksum, "Salin SHA256".into(), IconName::Hash, "", false));
            }
            more.push((MenuAction::CompressZst, "Kompres ke tar.zst (tercepat)".into(), IconName::Zap, "", false));
            more.push((MenuAction::Compress7z, "Kompres ke 7z (terkecil)".into(), IconName::Archive, "", false));
            if self.in_trash() {
                more.push((MenuAction::RestoreTrash, "Pulihkan".into(), IconName::Undo2, "", false));
                more.push((MenuAction::EmptyTrash, "Kosongkan Sampah".into(), IconName::Trash, "", false));
            }
            more.push((MenuAction::DiskAnalyzer, "Analisis Disk".into(), IconName::HardDrive, "", false));
            more.push((MenuAction::AiAsk, "Tanya AI".into(), IconName::Zap, "", false));
            more.push((MenuAction::Properties, "Properti".into(), IconName::Info, "Alt+Enter", false));
            more.push((MenuAction::DeleteForever, "Hapus Permanen".into(), IconName::CircleX, "Shift+Del", false));
        } else {
            items.push((MenuAction::Paste, "Tempel".into(), IconName::ClipboardPaste, "Ctrl+V", !can_paste));
            items.push((MenuAction::NewFolder, "Folder Baru".into(), IconName::FolderPlus, "Ctrl+Shift+N", false));
            items.push((MenuAction::SelectAll, "Pilih Semua".into(), IconName::SquareCheck, "Ctrl+A", false));
            items.push((MenuAction::Refresh, "Muat Ulang".into(), IconName::RefreshCw, "Ctrl+R", false));
            more.push((MenuAction::OpenTerminal, "Buka di Terminal".into(), IconName::Terminal, "", false));
            more.push((MenuAction::CopyPath, "Salin Jalur Folder".into(), IconName::Link, "", false));
            more.push((MenuAction::AddBookmark, "Sematkan Folder Ini".into(), IconName::Bookmark, "Ctrl+D", false));
            for (ix, app) in self.browsers.iter().enumerate() {
                more.push((MenuAction::OpenBrowser(ix),
                    format!("Buka Folder di {}", app.name), IconName::Globe, "", false));
            }
            more.push((MenuAction::CopyUri, "Salin URI Folder".into(), IconName::Link, "", false));
            if self.in_trash() {
                more.push((MenuAction::EmptyTrash, "Kosongkan Sampah".into(), IconName::Trash, "", false));
            }
            more.push((MenuAction::DiskAnalyzer, "Analisis Disk Folder Ini".into(), IconName::HardDrive, "", false));
            more.push((MenuAction::AiAsk, "Tanya AI tentang Folder Ini".into(), IconName::Zap, "", false));
            more.push((MenuAction::Properties, "Properti Folder".into(), IconName::Info, "Alt+Enter", false));
        }
        let row_h = 33.;
        let menu_w = 244f32.min((win_w - 16.).max(180.));
        let menu_h = ((items.len() + 1) as f32 * row_h + 18.).min((win_h - 16.).max(160.));
        let sub_h = (more.len() as f32 * row_h + 14.).min((win_h - 16.).max(160.));
        let x = f32::from(pos.x).min(win_w - menu_w - 8.).max(4.);
        // flip above the click point when there is not enough room below
        let click_y = f32::from(pos.y);
        let y = if click_y + menu_h + 8. > win_h {
            (click_y - menu_h).max(4.)
        } else {
            click_y
        };
        let sub_x = if x + menu_w + 4. + menu_w <= win_w - 4. {
            x + menu_w + 4.
        } else if x - menu_w - 4. >= 4. {
            x - menu_w - 4.
        } else {
            x // narrow window: submenu overlays, still fully on-screen
        };
        // submenu bottom aligns with main menu bottom, clamped on-screen
        let sub_y = (y + menu_h - sub_h).clamp(4., (win_h - sub_h - 8.).max(4.));
        let render_item = |cx: &mut Context<Self>, (action, label, ic, shortcut, disabled): MenuItem| {
            let danger = action == MenuAction::DeleteForever;
            div().id(SharedString::from(format!("menu-{label}")))
                .flex().items_center().gap_2().px_2().py_1p5().rounded(px(6.))
                .when(!disabled, |d| d.cursor_pointer().hover(|s| s.bg(primary_container())))
                .child(icon(ic, 15., if danger { rgb(0xff3b30).into() } else if disabled { rgba(0x51515466).into() } else { on_variant() }))
                .child(div().flex_1().text_size(px(13.))
                    .text_color(if danger { rgb(0xff3b30).into() } else if disabled { rgba(0x51515466).into() } else { on_surface() })
                    .child(label))
                .child(div().text_size(px(11.)).text_color(on_variant()).child(shortcut))
                .when(!disabled, |d| d.on_click(cx.listener(move |this, _, window, cx| {
                    this.menu_sub_open = false;
                    this.menu_action(action, window, cx);
                })))
        };
        let sub_open = self.menu_sub_open;
        overlays.push(
            div().absolute().inset_0()
                .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                    this.menu = None;
                    this.menu_sub_open = false;
                    cx.notify();
                }))
                .on_mouse_down(MouseButton::Right, cx.listener(|this, _, _, cx| {
                    this.menu = None;
                    this.menu_sub_open = false;
                    cx.notify();
                }))
                .child(anim_fade_slide(
                    div().absolute().left(px(x)).top(px(y)).w(px(menu_w)).child(
                    div().id("menu-scroll").w_full().max_h(px(menu_h)).overflow_y_scroll()
                        .on_mouse_down(MouseButton::Left, cx.listener(|_, _, _, cx| cx.stop_propagation()))
                        .on_mouse_down(MouseButton::Right, cx.listener(|_, _, _, cx| cx.stop_propagation()))
                        .flex().flex_col().p_1p5().gap_0p5()
                        .rounded(px(10.)).bg(surface())
                        .border_1().border_color(outline()).shadow_lg()
                        .children(items.into_iter().map(|item| render_item(cx, item)))
                        .child(div().h(px(1.)).bg(rgba(0xd2d2d799)).my_0p5())
                        .child(
                            div().id("menu-more")
                                .flex().items_center().gap_2().px_2().py_1p5().rounded(px(6.))
                                .cursor_pointer()
                                .when(sub_open, |d| d.bg(primary_container()))
                                .hover(|s| s.bg(primary_container()))
                                .child(icon(IconName::Ellipsis, 15., on_variant()))
                                .child(div().flex_1().text_size(px(13.))
                                    .text_color(on_surface()).child("Lainnya"))
                                .child(icon(IconName::ChevronRight, 14., on_variant()))
                                .on_hover(cx.listener(|this, hovered: &bool, _, cx| {
                                    if *hovered && !this.menu_sub_open {
                                        this.menu_sub_open = true;
                                        cx.notify();
                                    }
                                }))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.menu_sub_open = !this.menu_sub_open;
                                    cx.notify();
                                })),
                        )),
                    format!("menu-{x:.0}-{y:.0}"), 160, 0., 6.,
                ))
                .when(sub_open, |d| d.child(anim_fade_slide(
                    div().absolute().left(px(sub_x)).top(px(sub_y)).w(px(menu_w)).child(
                    div().id("submenu-scroll").w_full().max_h(px(sub_h)).overflow_y_scroll()
                        .on_mouse_down(MouseButton::Left, cx.listener(|_, _, _, cx| cx.stop_propagation()))
                        .on_mouse_down(MouseButton::Right, cx.listener(|_, _, _, cx| cx.stop_propagation()))
                        .flex().flex_col().p_1p5().gap_0p5()
                        .rounded(px(10.)).bg(surface())
                        .border_1().border_color(outline()).shadow_lg()
                        .children(more.into_iter().map(|item| render_item(cx, item)))),
                    format!("submenu-{sub_x:.0}-{sub_y:.0}"), 160, 6., 0.,
                )))
                .into_any_element(),
        );
    }

    overlays
    }

    fn overlay_dialogs(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
    let mut overlays: Vec<AnyElement> = Vec::new();
    if self.rename_target.is_some() {
        overlays.push(
            div().absolute().inset_0().flex().items_center().justify_center()
                .bg(rgba(0x00000040))
                .on_scroll_wheel(cx.listener(|_, _, _, cx| cx.stop_propagation()))
                .child(anim_fade_slide(div().child(
                    div().w(px(360.)).flex().flex_col().gap_3().p_4()
                        .rounded(px(12.)).bg(surface()).shadow_lg()
                        .child(div().text_size(px(14.)).font_weight(FontWeight::SEMIBOLD)
                            .text_color(on_surface()).child("Ganti Nama"))
                        .child(div().rounded(px(8.)).bg(card()).border_1().border_color(outline()).px_2().py_1().child(Input::new(&self.rename_input).appearance(false)))
                        .child(
                            div().flex().justify_end().gap_2()
                                .child(
                                    div().id("rename-cancel").px_3().py_1p5().rounded(px(6.))
                                        .bg(sidebar_bg()).cursor_pointer().hover(|s| s.bg(container_high()))
                                        .text_size(px(13.)).text_color(on_surface()).child("Batal")
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.rename_target = None;
                                            cx.notify();
                                        })),
                                )
                                .child(
                                    div().id("rename-ok").px_3().py_1p5().rounded(px(6.))
                                        .bg(primary()).cursor_pointer().hover(|s| s.bg(rgb(0x004999)))
                                        .text_size(px(13.)).font_weight(FontWeight::MEDIUM)
                                        .text_color(rgb(0xffffff)).child("Simpan")
                                        .on_click(cx.listener(|this, _, _, cx| this.commit_rename(cx))),
                                ),
                        ),
                ), "dlg".into(), 180, 0., 10.))
                .into_any_element(),
        );
    }

    if let Some(paths) = &self.confirm_delete {
        let n = paths.len();
        let first = paths.first()
            .and_then(|p| p.file_name()).map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let paths = paths.clone();
        overlays.push(
            div().absolute().inset_0().flex().items_center().justify_center()
                .bg(rgba(0x00000040))
                .child(anim_fade_slide(div().child(
                    div().w(px(380.)).flex().flex_col().gap_3().p_4()
                        .rounded(px(12.)).bg(surface()).shadow_lg()
                        .child(div().text_size(px(14.)).font_weight(FontWeight::SEMIBOLD)
                            .text_color(on_surface()).child("Hapus Permanen?"))
                        .child(div().text_size(px(13.)).text_color(on_variant()).child(format!(
                            "{n} item ({first}) akan dihapus permanen dan tidak bisa dikembalikan."
                        )))
                        .child(
                            div().flex().justify_end().gap_2()
                                .child(
                                    div().id("del-cancel").px_3().py_1p5().rounded(px(6.))
                                        .bg(sidebar_bg()).cursor_pointer().hover(|s| s.bg(container_high()))
                                        .text_size(px(13.)).text_color(on_surface()).child("Batal")
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.confirm_delete = None;
                                            cx.notify();
                                        })),
                                )
                                .child(
                                    div().id("del-ok").px_3().py_1p5().rounded(px(6.))
                                        .bg(rgb(0xff3b30)).cursor_pointer().hover(|s| s.bg(rgb(0xd70015)))
                                        .text_size(px(13.)).font_weight(FontWeight::MEDIUM)
                                        .text_color(rgb(0xffffff)).child("Hapus Permanen")
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.do_delete_forever(paths.clone(), cx);
                                        })),
                                ),
                        ),
                ), "dlg".into(), 180, 0., 10.))
                .into_any_element(),
        );
    }

    overlays
    }

    fn overlay_open_props(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
    let mut overlays: Vec<AnyElement> = Vec::new();
    if let Some((path, mime, apps)) = &self.open_with {
        let path = path.clone();
        let mime = mime.clone();
        let apps = apps.clone();
        let file_name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        overlays.push(
            div().absolute().inset_0().flex().items_center().justify_center()
                .bg(rgba(0x00000040))
                .child(anim_fade_slide(div().child(
                    div().w(px(400.)).max_h(px(520.)).flex().flex_col().gap_3().p_4()
                        .rounded(px(12.)).bg(surface()).shadow_lg()
                        .child(div().text_size(px(14.)).font_weight(FontWeight::SEMIBOLD)
                            .text_color(on_surface())
                            .child(format!("Buka \"{file_name}\" Dengan")))
                        .child(div().text_size(px(12.)).text_color(on_variant())
                            .child(format!("Tipe: {mime}")))
                        .child(
                            div().id("open-with-list").flex_1().min_h_0().overflow_y_scroll()
                                .flex().flex_col().gap_0p5()
                                .when(apps.is_empty(), |d| d.child(
                                    div().px_2().py_2().text_size(px(13.)).text_color(on_variant())
                                        .child("Tidak ada aplikasi terdaftar untuk tipe ini."),
                                ))
                                .children(apps.into_iter().map(|app| {
                                    let exec = app.exec.clone();
                                    let desktop = app.desktop_file.clone();
                                    let path = path.clone();
                                    let mime = mime.clone();
                                    div().id(SharedString::from(format!("app-{}", app.desktop_file)))
                                        .flex().items_center().gap_2().px_2().py_2().rounded(px(6.))
                                        .cursor_pointer().hover(|s| s.bg(primary_container()))
                                        .child(icon(IconName::AppWindow, 18., primary()))
                                        .child(div().flex_1().text_size(px(13.))
                                            .text_color(on_surface()).child(app.name.clone()))
                                        .when(app.is_default, |d| d.child(
                                            div().px_1p5().py_0p5().rounded_full().bg(primary_container())
                                                .text_size(px(11.)).text_color(primary())
                                                .child("Default"),
                                        ))
                                        .when(!app.is_default, |d| {
                                            let desktop = desktop.clone();
                                            let mime = mime.clone();
                                            d.child(
                                                div().id(SharedString::from(format!("app-def-{}", app.desktop_file)))
                                                    .px_1p5().py_0p5().rounded(px(4.)).cursor_pointer()
                                                    .hover(|s| s.bg(container_high()))
                                                    .text_size(px(11.)).text_color(on_variant())
                                                    .child("Jadikan default")
                                                    .on_click(cx.listener(move |this, _, _, cx| {
                                                        let _ = std::process::Command::new("xdg-mime")
                                                            .args(["default", &desktop, &mime])
                                                            .status();
                                                        this.status_msg = Some(format!(
                                                            "Aplikasi default {mime} diubah"));
                                                        this.open_with = None;
                                                        cx.notify();
                                                    })),
                                            )
                                        })
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            launch_app(&exec, &path);
                                            this.open_with = None;
                                            cx.notify();
                                        }))
                                })),
                        )
                        .child(
                            div().flex().justify_end()
                                .child(
                                    div().id("ow-cancel").px_3().py_1p5().rounded(px(6.))
                                        .bg(sidebar_bg()).cursor_pointer().hover(|s| s.bg(container_high()))
                                        .text_size(px(13.)).text_color(on_surface()).child("Batal")
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.open_with = None;
                                            cx.notify();
                                        })),
                                ),
                        ),
                ), "dlg".into(), 180, 0., 10.))
                .into_any_element(),
        );
    }

    if let Some(path) = &self.properties {
        let path = path.clone();
        let md = std::fs::metadata(&path).ok();
        let is_dir = path.is_dir();
        let mode = md.as_ref().map(|m| mode_of(m)).unwrap_or(0);
        let size_text = if is_dir {
            match self.props_size {
                Some((bytes, count)) => format!("{} ({count} item)", fmt_size(bytes)),
                None => "Menghitung…".into(),
            }
        } else {
            md.as_ref().map(|m| fmt_size(m.len())).unwrap_or_else(|| "—".into())
        };
        let modified = md.as_ref().and_then(|m| m.modified().ok())
            .map(|t| fmt_time(Some(t))).unwrap_or_else(|| "—".into());
        let created = md.as_ref().and_then(|m| m.created().ok())
            .map(|t| fmt_time(Some(t))).unwrap_or_else(|| "—".into());
        let name = if path == home_dir() {
            user_name()
        } else {
            path.file_name().map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| path.display().to_string())
        };
        let perm_rows: Vec<(&'static str, u32)> = vec![
            ("Pemilik", 0o700), ("Grup", 0o070), ("Lainnya", 0o007),
        ];
        overlays.push(
            div().absolute().inset_0().flex().items_center().justify_center()
                .bg(rgba(0x00000040))
                .child(anim_fade_slide(div().child(
                    div().w(px(420.)).flex().flex_col().gap_3().p_4()
                        .rounded(px(12.)).bg(surface()).shadow_lg()
                        .child(
                            div().flex().items_center().gap_3()
                                .child(match self.thumbs.get(&path) {
                                    Some(t) => img(t.clone()).w(px(56.)).h(px(44.))
                                        .rounded(px(6.)).object_fit(ObjectFit::Contain)
                                        .into_any_element(),
                                    None => icon(
                                        if is_dir { IconName::Folder } else { IconName::File },
                                        40.,
                                        if is_dir { folder_blue() } else { on_variant() },
                                    ).into_any_element(),
                                })
                                .child(
                                    div().flex_1().min_w_0().flex().flex_col().gap_0p5()
                                        .child(div().truncate().text_size(px(15.))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(on_surface()).child(name))
                                        .child(div().truncate().text_size(px(12.))
                                            .text_color(on_variant())
                                            .child(path.display().to_string())),
                                ),
                        )
                        .child(
                            div().flex().flex_col().gap_2()
                                .child(info_row("Jenis", if is_dir { "Folder".into() } else { mime_of(&path) }))
                                .child(info_row("Ukuran", size_text))
                                .child(info_row("Diubah", modified))
                                .child(info_row("Dibuat", created))
                                .child(info_row("Pemilik", owner_of(&path)))
                                .child(info_row("Izin POSIX", fmt_perm(mode, is_dir))),
                        )
                        .child(
                            div().flex().flex_col().gap_1p5().pt_2()
                                .border_t_1().border_color(rgba(0xd2d2d799))
                                .child(section_label("Izin Akses"))
                                .children(perm_rows.into_iter().map(|(label, mask)| {
                                    let shift = match mask { 0o700 => 6, 0o070 => 3, _ => 0 };
                                    div().flex().items_center().gap_2()
                                        .child(div().w(px(70.)).text_size(px(13.))
                                            .text_color(on_surface()).child(label))
                                        .children([("Baca", 4u32), ("Tulis", 2), ("Eksekusi", 1)].into_iter().map(|(plabel, bit)| {
                                            let flag = bit << shift;
                                            let on = mode & flag != 0;
                                            let path = path.clone();
                                            div().id(SharedString::from(format!("perm-{label}-{plabel}")))
                                                .flex().items_center().gap_1p5().px_2().py_1()
                                                .rounded(px(6.)).cursor_pointer()
                                                .when(on, |d| d.bg(primary_container()))
                                                .when(!on, |d| d.bg(sidebar_bg()))
                                                .hover(|s| s.bg(container_high()))
                                                .child(icon(
                                                    if on { IconName::SquareCheck } else { IconName::Square },
                                                    14.,
                                                    if on { primary() } else { on_variant() },
                                                ))
                                                .child(div().text_size(px(12.))
                                                    .text_color(on_surface()).child(plabel))
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    let new_mode = if on { mode & !flag } else { mode | flag };
                                                    #[cfg(unix)]
                                                    {
                                                        use std::os::unix::fs::PermissionsExt;
                                                        let _ = std::fs::set_permissions(
                                                            &path,
                                                            std::fs::Permissions::from_mode(new_mode & 0o7777),
                                                        );
                                                    }
                                                    this.reload();
                                                    cx.notify();
                                                }))
                                        }))
                                })),
                        )
                        .child(
                            div().flex().justify_end().gap_2()
                                .child(
                                    div().id("props-copy").px_3().py_1p5().rounded(px(6.))
                                        .bg(sidebar_bg()).cursor_pointer().hover(|s| s.bg(container_high()))
                                        .text_size(px(13.)).text_color(on_surface()).child("Salin Jalur")
                                        .on_click(cx.listener({
                                            let path = path.clone();
                                            move |this, _, _, cx| {
                                                cx.write_to_clipboard(ClipboardItem::new_string(
                                                    path.display().to_string()));
                                                this.status_msg = Some("Jalur disalin.".into());
                                                cx.notify();
                                            }
                                        })),
                                )
                                .child(
                                    div().id("props-close").px_3().py_1p5().rounded(px(6.))
                                        .bg(primary()).cursor_pointer().hover(|s| s.bg(rgb(0x004999)))
                                        .text_size(px(13.)).font_weight(FontWeight::MEDIUM)
                                        .text_color(rgb(0xffffff)).child("Tutup")
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.properties = None;
                                            cx.notify();
                                        })),
                                ),
                        ),
                ), "dlg".into(), 180, 0., 10.))
                .into_any_element(),
        );
    }


    overlays
    }

    fn overlay_sort_job(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
    let mut overlays: Vec<AnyElement> = Vec::new();
    if self.settings_open {
        let toggle = |id: &'static str, label: &'static str, on: bool,
                      cx: &mut Context<Self>, f: fn(&mut Self)| {
            div().id(id).flex().items_center().gap_2().px_3().py_2p5().rounded(px(10.))
                .bg(card()).border_1().border_color(outline())
                .cursor_pointer().hover(|st| st.bg(primary_container()))
                .child(div().flex_1().text_size(px(13.)).text_color(on_surface()).child(label))
                .child(div().w(px(40.)).h(px(22.)).rounded_full().flex().items_center().px_0p5()
                    .bg(if on { primary() } else { outline() }).border_1().border_color(outline())
                    .when(on, |d| d.justify_end())
                    .child(div().w(px(18.)).h(px(18.)).rounded_full().bg(rgb(0xffffff))))
                .on_click(cx.listener(move |this, _, _, cx| {
                    f(this);
                    this.refresh_visible();
                    this.persist_settings();
                    cx.notify();
                }))
        };
        overlays.push(
            div().absolute().inset_0().flex().items_center().justify_center()
                .bg(rgba(0x00000040))
                .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                    this.settings_open = false;
                    cx.notify();
                }))
                .child(anim_fade_slide(div().child(
                    div().w(px(620.)).max_h(px(560.)).flex().flex_col()
                        .on_scroll_wheel(cx.listener(|_, _, _, cx| cx.stop_propagation()))
                        .on_mouse_down(MouseButton::Left, cx.listener(|_, _, _, cx| cx.stop_propagation()))
                        .rounded(px(14.)).bg(surface()).shadow_lg()
                        .border_1().border_color(outline())
                        .child(div().flex().items_center().gap_2().px_4().py_3()
                            .border_b_1().border_color(outline())
                            .child(icon(IconName::Settings, 18., primary()))
                            .child(div().flex_1().text_size(px(16.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(on_surface()).child("Pengaturan"))
                            .child(div().text_size(px(11.)).text_color(on_variant()).child("Neo Files"))
                            .child(div().id("settings-close").cursor_pointer()
                                .child(icon(IconName::X, 18., on_variant()))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.settings_open = false;
                                    cx.notify();
                                }))))
                        .child(div().id("settings-scroll").flex_1().min_h_0().overflow_y_scroll()
                            .on_scroll_wheel(cx.listener(|_, _, _, cx| cx.stop_propagation()))
                            .flex().flex_col().gap_2().p_4().bg(container_low())
                            .child(section_label("Tampilan"))
                            .child(div().flex().flex_wrap().gap_2().p_3().rounded(px(12.)).bg(card()).border_1().border_color(outline())
                                .children(THEMES.iter().enumerate().map(|(ix, t)| {
                                    let active = self.theme_ix == ix;
                                    div().id(SharedString::from(format!("set-theme-{ix}")))
                                        .w(px(132.)).flex().flex_col().gap_1p5().p_2()
                                        .rounded(px(10.)).cursor_pointer()
                                        .border_2().border_color(if active { primary() } else { outline() })
                                        .bg(rgb(t.surface))
                                        .hover(|st| st.border_color(primary()))
                                        .child(div().flex().gap_1()
                                            .child(div().w(px(22.)).h(px(16.)).rounded(px(4.)).bg(rgb(t.sidebar)))
                                            .child(div().flex_1().h(px(16.)).rounded(px(4.)).bg(rgb(t.accent_soft)))
                                            .child(div().w(px(16.)).h(px(16.)).rounded(px(4.)).bg(rgb(t.folder))))
                                        .child(div().text_size(px(11.))
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(rgb(t.text)).child(t.name))
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.theme_ix = ix;
                                            set_theme(ix); sync_kit_theme(cx);
                                            this.persist_settings();
                                            cx.notify();
                                        }))
                                })))
                            .child(toggle("set-sidebar", "Tampilkan bilah sisi", self.show_sidebar, cx,
                                |this| { this.show_sidebar = !this.show_sidebar; this.sidebar_anim += 1; }))
                            .child(toggle("set-inspector", "Tampilkan panel info", self.show_inspector, cx,
                                |this| { this.show_inspector = !this.show_inspector; this.inspector_anim += 1; }))
                            .child(toggle("set-hidden", "Tampilkan berkas tersembunyi", self.show_hidden, cx,
                                |this| this.show_hidden = !this.show_hidden))
                            .child(toggle("set-list", "Tampilan daftar (bukan ikon)", self.view == ViewMode::List, cx,
                                |this| this.view = if this.view == ViewMode::List { ViewMode::Grid } else { ViewMode::List }))
                            .child(section_label("Sortir"))
                            .child(div().flex().flex_wrap().gap_1p5().p_3().rounded(px(12.)).bg(card()).border_1().border_color(outline())
                                .children([SortMode::Name, SortMode::Date, SortMode::Created,
                                           SortMode::Size, SortMode::Kind, SortMode::Extension]
                                    .into_iter().map(|mode| {
                                        let active = self.sort == mode;
                                        div().id(SharedString::from(format!("set-sort-{}", mode.label())))
                                            .px_3().py_1p5().rounded_full().cursor_pointer()
                                            .border_1().border_color(if active { primary() } else { outline() })
                                            .when(active, |d| d.bg(primary_container()))
                                            .text_size(px(12.))
                                            .text_color(if active { sel_text() } else { on_surface() })
                                            .child(mode.label())
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.sort = mode;
                                                this.sort_desc = matches!(mode,
                                                    SortMode::Date | SortMode::Created | SortMode::Size);
                                                this.refresh_visible();
                                                this.persist_settings();
                                                cx.notify();
                                            }))
                                    })))
                            .child(toggle("set-desc", "Urutan menurun", self.sort_desc, cx,
                                |this| this.sort_desc = !this.sort_desc))
                            .child(toggle("set-folders", "Folder di atas", self.folders_first, cx,
                                |this| this.folders_first = !this.folders_first))
                            .child(section_label("Aksi Cepat"))
                            .child(div().flex().gap_2().p_3().rounded(px(12.)).bg(card()).border_1().border_color(outline())
                                .child(div().id("set-new-folder").px_3().py_1p5().rounded(px(6.))
                                    .bg(container_low()).cursor_pointer()
                                    .hover(|s| s.bg(primary_container()))
                                    .text_size(px(12.)).child("Folder Baru (Ctrl+Shift+N)")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.settings_open = false;
                                        this.new_folder(cx);
                                    })))
                                .child(div().id("set-new-tab").px_3().py_1p5().rounded(px(6.))
                                    .bg(container_low()).cursor_pointer()
                                    .hover(|s| s.bg(primary_container()))
                                    .text_size(px(12.)).child("Tab Baru (Ctrl+T)")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.settings_open = false;
                                        let path = this.cwd.clone();
                                        this.new_tab(path, cx);
                                    }))))
                            .child(section_label("AI"))
                            .child(div().p_3().rounded(px(12.)).bg(card()).border_1().border_color(outline()).text_size(px(12.)).text_color(on_variant())
                                .child(if load_ai_config().0.is_empty() {
                                    "API key belum diisi. Tempel API key OpenAI-compatible kamu, lalu Simpan. Key disimpan teks biasa di folder config Neo (ai.txt) — jangan bagikan berkas itu."
                                } else {
                                    "API key tersimpan. Tempel key baru untuk mengganti. Key disimpan teks biasa di ai.txt folder config Neo."
                                }))
                            .child(div().flex().gap_2().p_3().rounded(px(12.)).bg(card()).border_1().border_color(outline())
                                .child(div().flex_1().min_w_0()
                                    .child(Input::new(&self.ai_key_input).appearance(false)))
                                .child(div().id("set-ai-save").px_3().py_1p5().rounded(px(6.))
                                    .bg(primary()).cursor_pointer()
                                    .hover(|s| s.bg(rgb(0x004999)))
                                    .text_size(px(12.)).font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(0xffffff)).child("Simpan")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        let key = this.ai_key_input.read(cx).value().to_string();
                                        if !key.trim().is_empty() {
                                            save_ai_key(&key);
                                            this.status_msg = Some("API key AI tersimpan.".into());
                                        }
                                        cx.notify();
                                    }))))
                            .child(section_label("Tentang"))
                            .child(div().p_3().rounded(px(12.)).bg(card()).border_1().border_color(outline()).text_size(px(12.)).text_color(on_variant())
                                .child(format!("Neo Files 0.3.1 — Rust + GPUI. Tema aktif: {}. Pengaturan tersimpan di {}.",
                                    THEMES[self.theme_ix].name,
                                    settings_file().display()))),
                        ),
                ), "settings".into(), 180, 0., 10.))
                .into_any_element(),
        );
    }
    if self.theme_menu_open {
        overlays.push(
            div().absolute().inset_0()
                .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                    this.theme_menu_open = false;
                    cx.notify();
                }))
                .child(anim_fade_slide(div().absolute().right(px(16.)).top(px(96.)).w(px(300.)).child(
                    div().w_full().flex().flex_col().p_2().gap_1()
                        .on_mouse_down(MouseButton::Left, cx.listener(|_, _, _, cx| cx.stop_propagation()))
                        .rounded(px(12.)).bg(surface())
                        .border_1().border_color(outline()).shadow_lg()
                        .child(section_label("Tema"))
                        .children(THEMES.iter().enumerate().map(|(ix, t)| {
                            let active = self.theme_ix == ix;
                            div().id(SharedString::from(format!("theme-{ix}")))
                                .flex().items_center().gap_2().px_2().py_1p5().rounded(px(8.))
                                .cursor_pointer().hover(|st| st.bg(primary_container()))
                                .when(active, |d| d.bg(primary_container()))
                                .child(div().flex_none().flex().gap_0p5()
                                    .child(div().w(px(14.)).h(px(14.)).rounded(px(4.))
                                        .bg(rgb(t.sidebar)).border_1().border_color(outline()))
                                    .child(div().w(px(14.)).h(px(14.)).rounded(px(4.))
                                        .bg(rgb(t.accent)))
                                    .child(div().w(px(14.)).h(px(14.)).rounded(px(4.))
                                        .bg(rgb(t.surface)).border_1().border_color(outline())))
                                .child(div().flex_1().text_size(px(13.))
                                    .text_color(on_surface()).child(t.name))
                                .child(icon(if t.dark { IconName::Moon } else { IconName::Palette },
                                    13., on_variant()))
                                .when(active, |d| d.child(icon(IconName::Check, 14., primary())))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.theme_ix = ix;
                                    set_theme(ix); sync_kit_theme(cx);
                                    this.theme_menu_open = false;
                                    this.persist_settings();
                                    cx.notify();
                                }))
                        })),
                ), "theme-menu".into(), 160, 0., -6.)).into_any_element(),
        );
    }
    if self.sort_menu_open {
        overlays.push(
            div().absolute().inset_0()
                .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                    this.sort_menu_open = false;
                    cx.notify();
                }))
                .child(anim_fade_slide(div().absolute().right(px(260.)).top(px(96.)).w(px(230.)).child(
                    div().w_full()
                        .on_mouse_down(MouseButton::Left, cx.listener(|_, _, _, cx| cx.stop_propagation()))
                        .on_mouse_down(MouseButton::Right, cx.listener(|_, _, _, cx| cx.stop_propagation()))
                        .flex().flex_col().p_1p5().gap_0p5()
                        .rounded(px(10.)).bg(surface())
                        .border_1().border_color(outline()).shadow_lg()
                        .child(section_label("Urutkan menurut"))
                        .children([SortMode::Name, SortMode::Date, SortMode::Created, SortMode::Size, SortMode::Kind, SortMode::Extension]
                            .into_iter().map(|mode| {
                                let active = self.sort == mode;
                                div().id(SharedString::from(format!("sort-{}", mode.label())))
                                    .flex().items_center().gap_2().px_2().py_1p5().rounded(px(6.))
                                    .cursor_pointer().hover(|s| s.bg(primary_container()))
                                    .child(icon(
                                        if active { IconName::Check } else { IconName::Minus },
                                        14.,
                                        if active { primary() } else { rgba(0x00000000).into() },
                                    ))
                                    .child(div().flex_1().text_size(px(13.))
                                        .text_color(on_surface()).child(mode.label()))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        if this.sort == mode {
                                            this.sort_desc = !this.sort_desc;
                                        } else {
                                            this.sort = mode;
                                            this.sort_desc = matches!(mode, SortMode::Date | SortMode::Created | SortMode::Size);
                                        }
                                        this.sort_menu_open = false;
                                        this.refresh_visible();
                                        this.persist_settings();
                                        cx.notify();
                                    }))
                            }))
                        .child(div().h(px(1.)).bg(rgba(0xd2d2d799)).my_1())
                        .child(
                            div().id("sort-desc").flex().items_center().gap_2().px_2().py_1p5()
                                .rounded(px(6.)).cursor_pointer().hover(|s| s.bg(primary_container()))
                                .child(icon(
                                    if self.sort_desc { IconName::SquareCheck } else { IconName::Square },
                                    14., if self.sort_desc { primary() } else { on_variant() }))
                                .child(div().text_size(px(13.)).text_color(on_surface())
                                    .child("Urutan menurun"))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.sort_desc = !this.sort_desc;
                                    this.refresh_visible();
                                    cx.notify();
                                })),
                        )
                        .child(
                            div().id("sort-folders").flex().items_center().gap_2().px_2().py_1p5()
                                .rounded(px(6.)).cursor_pointer().hover(|s| s.bg(primary_container()))
                                .child(icon(
                                    if self.folders_first { IconName::SquareCheck } else { IconName::Square },
                                    14., if self.folders_first { primary() } else { on_variant() }))
                                .child(div().text_size(px(13.)).text_color(on_surface())
                                    .child("Folder di atas"))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.folders_first = !this.folders_first;
                                    this.refresh_visible();
                                    cx.notify();
                                })),
                        ),
                ), "sort-menu".into(), 160, 0., 6.))
                .into_any_element(),
        );
    }


    if let Some(job) = &self.job {
        let done = job.done.load(Ordering::Relaxed);
        let total = job.total.load(Ordering::Relaxed);
        let frac = if total > 0 { (done as f32 / total as f32).min(1.0) } else { 0.0 };
        let label = job.label.lock().map(|l| l.clone()).unwrap_or_default();
        let detail = if job.bytes {
            format!("{} / {} · {:.0}%", fmt_size(done), fmt_size(total), frac * 100.0)
        } else {
            format!("{done} / {total} · {:.0}%", frac * 100.0)
        };
        let job = job.clone();
        overlays.push(anim_fade_slide(
            div().absolute().right(px(16.)).bottom(px(44.)).w(px(320.)).child(
            div().w_full()
                .flex().flex_col().gap_2().p_3()
                .rounded(px(12.)).bg(surface())
                .border_1().border_color(outline()).shadow_lg()
                .child(
                    div().flex().items_center().gap_2()
                        .child(icon(IconName::Loader, 16., primary()))
                        .child(div().flex_1().min_w_0().truncate().text_size(px(13.))
                            .font_weight(FontWeight::MEDIUM).text_color(on_surface())
                            .child(label))
                        .child(
                            div().id("job-cancel").px_2().py_1().rounded(px(6.))
                                .bg(sidebar_bg()).cursor_pointer().hover(|s| s.bg(container_high()))
                                .text_size(px(12.)).text_color(rgb(0xd70015)).child("Batal")
                                .on_click(move |_, _, _| {
                                    job.cancel.store(true, Ordering::Relaxed);
                                }),
                        ),
                )
                .child(
                    div().w_full().h(px(6.)).rounded_full().bg(container_high())
                        .child(div().h_full().rounded_full().bg(primary())
                            .w(relative(frac))),
                )
                .child(div().text_size(px(12.)).text_color(on_variant()).child(detail))),
            "job-card".into(), 240, 0., 16.,
        ));
    }

    overlays
    }

    fn render_overlays(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let mut overlays = self.overlay_menu(window, cx);
        if self.palette_open {
            let q = self.palette_query.to_ascii_lowercase();
            let cmds: Vec<(&'static str, &'static str)> = PALETTE_COMMANDS.iter()
                .filter(|(_, label)| q.is_empty()
                    || label.to_ascii_lowercase().contains(&q))
                .cloned().collect();
            overlays.push(
                div().absolute().inset_0().flex().justify_center()
                    .bg(rgba(0x00000040))
                    .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                        this.palette_open = false;
                        cx.notify();
                    }))
                    .child(anim_fade_slide(div().mt(px(90.)).child(
                        div().w(px(520.)).flex().flex_col().gap_2().p_3()
                            .on_mouse_down(MouseButton::Left, cx.listener(|_, _, _, cx| cx.stop_propagation()))
                            .rounded(px(14.)).bg(surface()).shadow_lg()
                            .child(Input::new(&self.palette_input).appearance(false))
                            .children({
                                let start = if self.palette_ix >= 12 { self.palette_ix - 11 } else { 0 };
                                cmds.into_iter().enumerate().skip(start).take(12)
                                    .map(|(ix, (cmd, label))| {
                                let active = ix == self.palette_ix;
                                div().id(SharedString::from(format!("pal-{cmd}")))
                                    .flex().items_center().gap_2().px_2().py_1p5()
                                    .rounded(px(6.)).cursor_pointer()
                                    .when(active, |d| d.bg(sel_bg()))
                                    .hover(|st| st.bg(primary_container()))
                                    .child(icon(IconName::ChevronRight, 14.,
                                        if active { primary() } else { on_variant() }))
                                    .child(div().text_size(px(13.))
                                        .when(active, |d| d.font_weight(FontWeight::SEMIBOLD)
                                            .text_color(sel_text()))
                                        .when(!active, |d| d.text_color(on_surface()))
                                        .child(label))
                                    .on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
                                        if *hovered && this.palette_ix != ix {
                                            this.palette_ix = ix;
                                            cx.notify();
                                        }
                                    }))
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        this.run_palette_command(cmd, window, cx);
                                    }))
                                    }).collect::<Vec<_>>()
                            }),
                    ), "palette".into(), 180, 0., 10.))
                    .into_any_element(),
            );
        }
        if self.bulk_open {
            let count = self.selected.len();
            overlays.push(
                div().absolute().inset_0().flex().items_center().justify_center()
                    .bg(rgba(0x00000040))
                    .child(anim_fade_slide(div().child(
                        div().w(px(380.)).flex().flex_col().gap_3().p_4()
                            .rounded(px(12.)).bg(surface()).shadow_lg()
                            .child(div().text_size(px(14.)).font_weight(FontWeight::SEMIBOLD)
                                .text_color(on_surface())
                                .child(format!("Ganti Nama Massal ({count} berkas)")))
                            .child(div().text_size(px(12.)).text_color(on_variant())
                                .child("Hasil: Awalan-01, Awalan-02, … ekstensi dipertahankan."))
                            .child(Input::new(&self.bulk_input).appearance(false))
                            .child(div().flex().justify_end().gap_2()
                                .child(div().id("bulk-cancel").px_3().py_1p5().rounded(px(6.))
                                    .bg(sidebar_bg()).cursor_pointer()
                                    .hover(|st| st.bg(container_high()))
                                    .text_size(px(13.)).text_color(on_surface()).child("Batal")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.bulk_open = false;
                                        cx.notify();
                                    })))
                                .child(div().id("bulk-ok").px_3().py_1p5().rounded(px(6.))
                                    .bg(primary()).cursor_pointer()
                                    .hover(|st| st.bg(rgb(0x004999)))
                                    .text_size(px(13.)).font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(0xffffff)).child("Terapkan")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.apply_bulk_rename(cx);
                                    })))),
                    ), "bulk".into(), 180, 0., 10.))
                    .into_any_element(),
            );
        }
        if self.quicklook {
            if let Some(entry) = self.selected_entry() {
                let thumb = self.thumbs.get(&entry.path).cloned();
                overlays.push(
                    div().absolute().inset_0().flex().items_center().justify_center()
                        .bg(rgba(0x00000066))
                        .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                            this.quicklook = false;
                            cx.notify();
                        }))
                        .child(anim_fade_slide(div().child(
                            div().w(px(560.)).flex().flex_col().gap_3().p_4()
                                .on_mouse_down(MouseButton::Left, cx.listener(|_, _, _, cx| cx.stop_propagation()))
                                .rounded(px(14.)).bg(surface()).shadow_lg()
                                .child(match thumb {
                                    Some(t) => div().flex().justify_center()
                                        .child(img(t).max_w(px(520.)).h(px(340.))
                                            .object_fit(ObjectFit::Contain))
                                        .into_any_element(),
                                    None => div().flex().justify_center().py_6()
                                        .child(entry_icon(&entry, 96., rgb(0xffffff)))
                                        .into_any_element(),
                                })
                                .child(div().text_center().text_size(px(15.)).font_weight(FontWeight::SEMIBOLD)
                                    .text_color(on_surface()).child(entry.name.clone()))
                                .child(div().text_center().text_size(px(12.)).text_color(on_variant())
                                    .child(format!("{} · {} · {}",
                                        entry.kind,
                                        if entry.is_dir { "Folder".into() }
                                            else { fmt_size(entry.size) },
                                        fmt_time(entry.modified))))
                                .children(if !entry.is_dir && entry.size < 2_000_000 {
                                    text_preview_n(&entry.path, 24).map(|text| {
                                        div().id("quicklook-text").max_h(px(260.))
                                            .overflow_y_scroll().p_3().rounded(px(8.))
                                            .bg(container_low())
                                            .text_size(px(12.)).text_color(on_surface())
                                            .child(text)
                                    })
                                } else { None }),
                        ), "quicklook".into(), 180, 0., 10.))
                        .into_any_element(),
                );
            }
        }
        if self.analyzer_loading || self.analyzer.is_some() {
            let rows = self.analyzer.clone().unwrap_or_default();
            let total: u64 = rows.iter().map(|(_, b, _)| *b).sum();
            let max_b = rows.first().map(|(_, b, _)| *b).unwrap_or(1).max(1);
            overlays.push(
                div().absolute().inset_0().flex().items_center().justify_center()
                    .bg(rgba(0x00000040))
                    .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                        this.analyzer = None;
                        this.analyzer_loading = false;
                        cx.notify();
                    }))
                    .on_scroll(cx.listener(|_, _, _, cx| cx.stop_propagation()))
                    .child(anim_fade_slide(div().child(
                        div().w(px(640.)).h(px((f32::from(window.bounds().size.height) - 64.).clamp(320., 560.)))
                            .flex().flex_col().overflow_hidden()
                            .on_mouse_down(MouseButton::Left, cx.listener(|_, _, _, cx| cx.stop_propagation()))
                            .rounded(px(14.)).bg(surface()).shadow_lg()
                            .border_1().border_color(outline())
                            .child(div().flex_none().flex().items_center().gap_2().px_4().py_3()
                                .child(icon(IconName::HardDrive, 18., primary()))
                                .child(div().flex_1().min_w_0()
                                    .child(div().text_size(px(15.))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(on_surface()).child("Analisis Disk"))
                                    .child(div().truncate().text_size(px(11.))
                                        .text_color(on_variant())
                                        .child(format!("{} · total {}",
                                            self.cwd.display(), fmt_size(total)))))
                                .child(div().id("analyzer-close").cursor_pointer()
                                    .child(icon(IconName::X, 18., on_variant()))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.analyzer = None;
                                        this.analyzer_loading = false;
                                        cx.notify();
                                    }))))
                            .child(div().id("analyzer-scroll").flex_1().min_h_0()
                                .overflow_y_scroll().flex().flex_col().gap_1()
                                .px_3().pt_2().pb_4()
                                .when(self.analyzer_loading, |d| d.child(
                                    div().px_2().py_4().text_size(px(13.))
                                        .text_color(on_variant())
                                        .child("Memindai ukuran folder…")))
                                .children(rows.into_iter().map(|(path, bytes, is_dir)| {
                                    let name = path.file_name()
                                        .map(|n| n.to_string_lossy().into_owned())
                                        .unwrap_or_else(|| path.display().to_string());
                                    let frac = bytes as f32 / max_b as f32;
                                    let pct = if total > 0 {
                                        bytes as f32 / total as f32 * 100.0
                                    } else { 0.0 };
                                    let target = path.clone();
                                    div().id(SharedString::from(format!("an-{}", path.display())))
                                        .flex().flex_col().gap_1().px_2().py_1p5()
                                        .rounded(px(8.)).cursor_pointer()
                                        .hover(|st| st.bg(container_low()))
                                        .child(div().flex().items_center().gap_2()
                                            .child(icon(
                                                if is_dir { IconName::Folder }
                                                else { IconName::File },
                                                14., if is_dir { folder_blue() }
                                                else { on_variant() }))
                                            .child(div().flex_1().min_w_0().truncate()
                                                .text_size(px(13.)).text_color(on_surface())
                                                .child(name))
                                            .child(div().text_size(px(12.))
                                                .text_color(on_variant())
                                                .child(format!("{} · {:.1}%",
                                                    fmt_size(bytes), pct))))
                                        .child(div().w_full().h(px(6.)).rounded_full()
                                            .bg(container_high()).overflow_hidden()
                                            .child(div().h_full().rounded_full()
                                                .bg(primary()).w(relative(frac.min(1.0)))))
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.analyzer = None;
                                            if is_dir {
                                                this.navigate(target.clone(), cx);
                                            } else {
                                                this.selected.clear();
                                                this.selected.insert(target.clone());
                                                cx.notify();
                                            }
                                        }))
                                }))),
                    ), "analyzer".into(), 180, 0., 10.))
                    .into_any_element(),
            );
        }
        if self.ai_open {
            overlays.push(
                div().absolute().inset_0().flex().items_center().justify_center()
                    .bg(rgba(0x00000040))
                    .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                        this.ai_open = false;
                        cx.notify();
                    }))
                    .child(anim_fade_slide(div().child(
                        div().w(px(600.)).max_h(px(560.)).flex().flex_col()
                            .on_mouse_down(MouseButton::Left, cx.listener(|_, _, _, cx| cx.stop_propagation()))
                            .rounded(px(14.)).bg(surface()).shadow_lg()
                            .border_1().border_color(outline())
                            .child(div().flex().items_center().gap_2().px_4().py_3()
                                .child(icon(IconName::Zap, 18., primary()))
                                .child(div().flex_1().text_size(px(15.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(on_surface()).child("Asisten AI Neo"))
                                .child(div().id("ai-close").cursor_pointer()
                                    .child(icon(IconName::X, 18., on_variant()))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.ai_open = false;
                                        cx.notify();
                                    }))))
                            .child(div().id("ai-scroll").flex_1().min_h_0()
                                .overflow_y_scroll().p_4()
                                .child(div().text_size(px(13.)).line_height(px(19.))
                                    .text_color(on_surface())
                                    .child(if self.ai_busy {
                                        "AI sedang menganalisis…".to_string()
                                    } else {
                                        self.ai_result.clone().unwrap_or_default()
                                    }))),
                    ), "ai".into(), 180, 0., 10.))
                    .into_any_element(),
            );
        }
        if let Some(parent) = self.crumb_menu.clone() {
            let mut subs: Vec<PathBuf> = std::fs::read_dir(&parent)
                .map(|rd| rd.flatten().map(|i| i.path())
                    .filter(|p| p.is_dir())
                    .filter(|p| self.show_hidden || !p.file_name()
                        .map(|n| n.to_string_lossy().starts_with('.'))
                        .unwrap_or(false))
                    .collect())
                .unwrap_or_default();
            subs.sort();
            subs.truncate(30);
            overlays.push(
                div().absolute().inset_0()
                    .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                        this.crumb_menu = None;
                        cx.notify();
                    }))
                    .child(anim_fade_slide(
                        div().absolute().left(px(300.)).top(px(52.)).w(px(280.)).child(
                        div().w_full().max_h(px(420.)).flex().flex_col().p_1p5().gap_0p5()
                            .on_mouse_down(MouseButton::Left, cx.listener(|_, _, _, cx| cx.stop_propagation()))
                            .rounded(px(10.)).bg(surface())
                            .border_1().border_color(outline()).shadow_lg()
                            .child(section_label("Subfolder"))
                            .when(subs.is_empty(), |d| d.child(
                                div().px_2().py_1().text_size(px(12.))
                                    .text_color(on_variant())
                                    .child("Tidak ada subfolder")))
                            .children(subs.into_iter().map(|path| {
                                let name = path.file_name()
                                    .map(|n| n.to_string_lossy().into_owned())
                                    .unwrap_or_else(|| path.display().to_string());
                                let target = path.clone();
                                div().id(SharedString::from(format!("crumb-sub-{}", path.display())))
                                    .flex().items_center().gap_2().px_2().py_1p5()
                                    .rounded(px(6.)).cursor_pointer()
                                    .hover(|st| st.bg(primary_container()))
                                    .child(icon(IconName::Folder, 14., folder_blue()))
                                    .child(div().flex_1().min_w_0().truncate()
                                        .text_size(px(13.)).text_color(on_surface())
                                        .child(name))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.crumb_menu = None;
                                        this.navigate(target.clone(), cx);
                                    }))
                            }))),
                        "crumb-menu".into(), 160, 0., 6.))
                    .into_any_element(),
            );
        }
        overlays.extend(self.overlay_dialogs(window, cx));
        overlays.extend(self.overlay_open_props(window, cx));
        overlays.extend(self.overlay_sort_job(window, cx));
        overlays
    }


}


// ---------------------------------------------------------------- pieces
fn icon(name: IconName, px_size: f32, color: Hsla) -> Div {
    div().flex_none().text_size(px(px_size)).text_color(color).child(name)
}

fn sidebar_item(
    id: String,
    name: IconName,
    label: String,
    active: bool,
    icon_color: Hsla,
) -> Stateful<Div> {
    div().id(SharedString::from(id))
        .h(px(28.)).flex().items_center().gap_2().px_2p5().rounded(px(6.))
        .cursor_pointer()
        .when(active, |d| d.bg(sel_bg()))
        .when(!active, |d| d.hover(|s| s.bg(container_low())))
        .child(icon(name, 16., if active { primary() } else { icon_color }))
        .child(
            div().flex_1().min_w_0().truncate().text_size(px(13.))
                .text_color(if active { sel_text() } else { on_variant() })
                .when(active, |d| d.font_weight(FontWeight::SEMIBOLD))
                .child(label),
        )
}

fn section_label(label: &'static str) -> Div {
    div().px_2().py_1().text_size(px(12.)).font_weight(FontWeight::SEMIBOLD)
        .text_color(on_variant()).child(label.to_uppercase())
}

impl Render for Neo {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.ensure_thumbs(cx);
        let width = f32::from(window.bounds().size.width);
        // sidebar 240 + inspector 288 (if shown) + horizontal padding 48
        self.persist_settings();
        let inspector_w = if self.show_inspector && !self.picker { 288. } else { 0. };
        let sidebar_w = if self.show_sidebar { 240. } else { 0. };
        let avail_w = (width - sidebar_w - inspector_w - 48.).max(150.);
        let cols = ((avail_w / 100.).floor() as usize).clamp(1, 18);
        let tile_w = ((avail_w - (cols.saturating_sub(1)) as f32 * 4.) / cols as f32).max(88.);
        if cols != self.grid_cols {
            self.grid_cols = cols;
            self.rebuild_grid_sizes();
        }


        let sidebar = self.render_sidebar(cx);
        let toolbar = self.render_toolbar(cx);
        let body = self.render_body(tile_w, cx);
        let inspector = if self.picker { div().into_any_element() } else { self.render_inspector(cx) };
        let footer = self.render_footer();
        let picker_bar = if self.picker { Some(self.render_picker_bar(cx)) } else { None };
        let tab_bar = self.render_tab_bar(cx);
        let overlays = self.render_overlays(window, cx);

        div()
            .id("neo-root")
            .relative()
            .track_focus(&self.focus)
            .size_full().flex().bg(surface()).text_color(on_surface())
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                let ks = &event.keystroke;
                // dialogs first
                if this.rename_target.is_some() {
                    match ks.key.as_str() {
                        "enter" => this.commit_rename(cx),
                        "escape" => { this.rename_target = None; cx.notify(); }
                        _ => {}
                    }
                    return;
                }
                if this.editing_path {
                    match ks.key.as_str() {
                        "enter" => {
                            let raw = this.path_input.read(cx).value().to_string();
                            this.editing_path = false;
                            let expanded = if let Some(rest) = raw.strip_prefix("~/") {
                                home_dir().join(rest)
                            } else if raw == "~" {
                                home_dir()
                            } else {
                                PathBuf::from(raw.trim())
                            };
                            if expanded.is_dir() {
                                this.navigate(expanded, cx);
                            } else {
                                this.status_msg = Some("Jalur tidak ditemukan".into());
                                cx.notify();
                            }
                        }
                        "escape" => { this.editing_path = false; cx.notify(); }
                        _ => {}
                    }
                    return;
                }
                if this.open_with.is_some() || this.properties.is_some() {
                    if ks.key == "escape" {
                        this.open_with = None;
                        this.properties = None;
                        cx.notify();
                    }
                    return;
                }
                if this.confirm_delete.is_some() {
                    match ks.key.as_str() {
                        "escape" => { this.confirm_delete = None; cx.notify(); }
                        _ => {}
                    }
                    return;
                }
                if this.palette_open {
                    let q = this.palette_query.to_ascii_lowercase();
                    let cmds: Vec<&str> = PALETTE_COMMANDS.iter()
                        .filter(|(_, label)| q.is_empty()
                            || label.to_ascii_lowercase().contains(&q))
                        .map(|(cmd, _)| *cmd).collect();
                    match ks.key.as_str() {
                        "escape" => { this.palette_open = false; cx.notify(); }
                        "down" if !cmds.is_empty() => {
                            this.palette_ix = (this.palette_ix + 1) % cmds.len();
                            cx.notify();
                        }
                        "up" if !cmds.is_empty() => {
                            this.palette_ix = if this.palette_ix == 0 {
                                cmds.len() - 1
                            } else { this.palette_ix - 1 };
                            cx.notify();
                        }
                        "enter" => {
                            if let Some(cmd) = cmds.get(this.palette_ix.min(
                                cmds.len().saturating_sub(1))) {
                                let cmd = *cmd;
                                this.run_palette_command(cmd, window, cx);
                            }
                        }
                        _ => {}
                    }
                    return;
                }
                if this.bulk_open {
                    match ks.key.as_str() {
                        "enter" => this.apply_bulk_rename(cx),
                        "escape" => { this.bulk_open = false; cx.notify(); }
                        _ => {}
                    }
                    return;
                }
                if this.quicklook {
                    if ks.key == "escape" || ks.key == "space" {
                        this.quicklook = false;
                        cx.notify();
                    }
                    return;
                }
                if (this.analyzer.is_some() || this.analyzer_loading) && ks.key == "escape" {
                    this.analyzer = None;
                    this.analyzer_loading = false;
                    cx.notify();
                    return;
                }
                if this.sort_menu_open && ks.key == "escape" {
                    this.sort_menu_open = false;
                    cx.notify();
                    return;
                }
                if this.settings_open && ks.key == "escape" {
                    this.settings_open = false;
                    cx.notify();
                    return;
                }
                if this.menu.is_some() && ks.key == "escape" {
                    this.menu = None;
                    cx.notify();
                    return;
                }
                if this.picker && ks.key == "escape" {
                    std::process::exit(0);
                }
                if this.picker && ks.key == "enter"
                    && !this.search.read(cx).focus_handle(cx).is_focused(window) {
                    this.picker_confirm(cx);
                    return;
                }
                // don't steal keys from the search box
                if this.search.read(cx).focus_handle(cx).is_focused(window) {
                    return;
                }
                let ctrl = ks.modifiers.control;
                if ctrl {
                    if let Ok(n) = ks.key.parse::<usize>() {
                        if (1..=9).contains(&n) && n <= this.tabs.len() {
                            this.switch_tab(n - 1, cx);
                            return;
                        }
                    }
                }
                match ks.key.as_str() {
                    "backspace" if !ctrl => {
                        if let Some(p) = this.cwd.parent().map(|p| p.to_path_buf()) {
                            this.navigate(p, cx);
                        }
                    }
                    "h" if ctrl => {
                        this.show_hidden = !this.show_hidden;
                        this.refresh_visible();
                        cx.notify();
                    }
                    "r" if ctrl => { this.reload(); cx.notify(); }
                    "i" if ctrl => this.toggle_inspector(cx),
                    "b" if ctrl => this.toggle_sidebar(cx),
                    "p" if ctrl && ks.modifiers.shift => {
                        this.sort_menu_open = false;
                        this.menu = None;
                        this.palette_open = true;
                        this.palette_query.clear();
                        this.palette_ix = 0;
                        this.palette_input.update(cx, |state, cx| {
                            state.set_value("", window, cx);
                            state.focus(window, cx);
                        });
                        cx.notify();
                    }
                    "space" if !ctrl => { this.quicklook = true; cx.notify(); }
                    "l" if ctrl => {
                        this.editing_path = true;
                        let cwd = this.cwd.display().to_string();
                        this.path_input.update(cx, |state, cx| {
                            state.set_value(cwd, window, cx);
                            state.focus(window, cx);
                        });
                        cx.notify();
                    }
                    "c" if ctrl => this.do_copy(ClipMode::Copy, cx),
                    "x" if ctrl => this.do_copy(ClipMode::Cut, cx),
                    "v" if ctrl => this.do_paste(cx),
                    "a" if ctrl => {
                        this.selected = this.visible.iter()
                            .map(|&i| this.entries[i].path.clone()).collect();
                        cx.notify();
                    }
                    "z" if ctrl => this.do_undo(cx),
                    "n" if ctrl && ks.modifiers.shift => this.new_folder(cx),
                    "t" if ctrl => {
                        let path = this.selected_entry().filter(|e| e.is_dir)
                            .map(|e| e.path).unwrap_or_else(|| this.cwd.clone());
                        this.new_tab(path, cx);
                    }
                    "w" if ctrl => {
                        let ix = this.active_tab;
                        this.close_tab(ix, cx);
                    }
                    "d" if ctrl => {
                        let path = this.selected_entry().filter(|e| e.is_dir)
                            .map(|e| e.path).unwrap_or_else(|| this.cwd.clone());
                        this.add_bookmark(path, cx);
                    }
                    "tab" if ctrl => {
                        let next = if ks.modifiers.shift {
                            (this.active_tab + this.tabs.len() - 1) % this.tabs.len()
                        } else {
                            (this.active_tab + 1) % this.tabs.len()
                        };
                        this.switch_tab(next, cx);
                    }
                    "f2" => this.start_rename(window, cx),
                    "delete" if ks.modifiers.shift => {
                        let paths = this.selected_paths();
                        if !paths.is_empty() {
                            this.confirm_delete = Some(paths);
                            cx.notify();
                        }
                    }
                    "delete" => this.do_trash(cx),
                    "enter" if ks.modifiers.alt => this.show_properties(cx),
                    "enter" => {
                        if let Some(e) = this.selected_entry() {
                            this.open_entry(&e, cx);
                        }
                    }
                    _ => {}
                }
            }))
            .child({
                let open = self.show_sidebar;
                div().flex_none().h_full().overflow_hidden()
                    .child(sidebar)
                    .with_animation(
                        SharedString::from(format!("sidebar-{}", self.sidebar_anim)),
                        Animation::new(std::time::Duration::from_millis(240))
                            .with_easing(ease_out),
                        move |el, delta| {
                            let w = if open { 240. * delta } else { 240. * (1.0 - delta) };
                            el.w(px(w)).opacity(if open { delta } else { 1.0 - delta })
                        },
                    )
            })
            .child(
                div().flex_1().min_w_0().h_full().flex().flex_col()
                    .child(toolbar)
                    .when(self.tabs.len() > 1, |d| d.child(tab_bar))
                    .child(
                        div().flex_1().min_h_0().flex()
                            .child(
                                div().id("canvas").flex_1().min_w_0().flex().flex_col().bg(surface())
                                    .on_mouse_down(MouseButton::Right, cx.listener(|this, event: &MouseDownEvent, _, cx| {
                                        if this.menu.is_none() {
                                            this.selected.clear();
                                            this.menu = Some((event.position, false)); this.menu_sub_open = false;
                                            cx.notify();
                                        }
                                    }))
                                    .drag_over::<ExternalPaths>(|style, _, _, _| style.bg(primary_container()))
                                    .on_drop(cx.listener(|this, ext: &ExternalPaths, _, cx| {
                                        let target = this.cwd.clone();
                                        this.drop_into(target, ext.paths().to_vec(), true, cx);
                                    }))
                                    .child(anim_fade_slide(
                                        div().flex_1().min_h_0().flex().flex_col().child(body),
                                        format!("body-{}-{:?}-{}-{}", self.cwd.display(),
                                            self.view, self.recent_mode,
                                            self.tag_filter.clone().unwrap_or_default()),
                                        220, 14., 0.,
                                    )),
                            )
                            .child({
                                let open = self.show_inspector && !self.picker;
                                div().flex_none().h_full().overflow_hidden()
                                    .child(div().w(px(288.)).h_full().flex().child(inspector))
                                    .with_animation(
                                        SharedString::from(format!("inspector-{}", self.inspector_anim)),
                                        Animation::new(std::time::Duration::from_millis(240))
                                            .with_easing(ease_out),
                                        move |el, delta| {
                                            let w = if open { 288. * delta } else { 288. * (1.0 - delta) };
                                            el.w(px(w)).opacity(if open { delta } else { 1.0 - delta })
                                        },
                                    )
                            }),
                    )
                    .children(picker_bar)
                    .when(!self.picker, |d| d.child(footer)),
            )
            .children(overlays)
    }
}

fn info_row(label: &'static str, value: String) -> Div {
    div().flex().items_center().justify_between().gap_2().px_3().py_2()
        .child(div().text_size(px(12.)).text_color(on_variant()).child(label))
        .child(div().text_size(px(12.)).text_color(on_surface()).child(value))
}


static PICKER: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

fn main() {
    let picker = std::env::args().any(|a| a == "--picker");
    PICKER.store(picker, std::sync::atomic::Ordering::Relaxed);
    let start_path = std::env::args().skip(1)
        .find(|a| !a.starts_with("--"))
        .map(PathBuf::from)
        .filter(|p| p.is_dir())
        .unwrap_or_else(home_dir);
    if !picker && forward_to_running(&start_path) {
        return;
    }
    let open_rx = Arc::new(Mutex::new(Some(spawn_instance_server())));
    application()
        .with_assets(assets::NeoAssets)
        .run(move |cx| {
            init(cx);
            let bounds = Bounds::centered(None, size(px(1280.), px(820.)), cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                app_id: Some("neo".into()),
                titlebar: Some(TitlebarOptions {
                    title: Some("Neo".into()),
                    appears_transparent: false,
                    traffic_light_position: None,
                }),
                ..Default::default()
            };
            open_window(options, cx, move |window, cx| {
                let rx = open_rx.lock().unwrap().take().expect("instance server");
                let neo = cx.new(|cx| Neo::new(window, cx, rx));
                let focus = neo.read(cx).focus.clone();
                window.focus(&focus, cx);
                neo
            })
            .detach_and_log_err(cx);
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tempdir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("neo-test-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn unique_dest_adds_salinan() {
        let dir = tempdir("unique");
        std::fs::write(dir.join("a.txt"), "x").unwrap();
        assert_eq!(unique_dest(&dir, "a.txt"), dir.join("a salinan 2.txt"));
        assert_eq!(unique_dest(&dir, "b.txt"), dir.join("b.txt"));
    }

    #[test]
    fn copy_and_move_recursive() {
        let dir = tempdir("copy");
        let src = dir.join("src");
        std::fs::create_dir_all(src.join("sub")).unwrap();
        std::fs::write(src.join("sub/f.txt"), "halo").unwrap();
        let dst = dir.join("dst");
        copy_recursive(&src, &dst).unwrap();
        assert_eq!(std::fs::read_to_string(dst.join("sub/f.txt")).unwrap(), "halo");
        let moved = dir.join("moved");
        move_path(&dst, &moved).unwrap();
        assert!(!dst.exists());
        assert!(moved.join("sub/f.txt").exists());
    }

    #[test]
    fn perm_format() {
        assert_eq!(fmt_perm(0o755, true), "drwxr-xr-x");
        assert_eq!(fmt_perm(0o644, false), "-rw-r--r--");
    }
}
