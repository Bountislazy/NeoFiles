//! Sistem ikon Neo: folder/berkas multi-layer SVG (alpha mask GPUI
//! diwarnai per layer), badge status, pill ekstensi, chip tag.

use std::path::Path;

use gpui_kit::prelude::*;
use gpui_kit::*;

pub mod palette {
    use gpui_kit::{rgb, rgba, Rgba};
    pub fn white() -> Rgba { rgb(0xffffff) }
    pub fn border_subtle() -> Rgba { rgb(0xcbd5e1) }
    pub fn text_primary() -> Rgba { rgb(0x1e293b) }
    pub fn slate() -> Rgba { rgb(0x64748b) }
    pub fn fold_fill() -> Rgba { rgb(0xe2e8f0) }
    pub fn azure() -> Rgba { rgb(0x288eff) }
    pub fn cobalt() -> Rgba { rgb(0x105ac2) }
    pub fn sky_tab() -> Rgba { rgb(0x8ec5ff) }
    pub fn folder_fill() -> Rgba { rgb(0xe6f2ff) }
    pub fn hidden_fill() -> Rgba { rgba(0xf1f5f988) }
    pub fn hidden_stroke() -> Rgba { rgb(0x94a3b8) }
    pub fn coral() -> Rgba { rgb(0xef4444) }
}
use palette as p;
use crate::theme;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FolderKind {
    Plain, Home, Desktop, Documents, Downloads, Music, Pictures, Videos, Projects,
}

impl FolderKind {
    pub fn from_path(path: &Path, home: &Path) -> Self {
        if path == home {
            return FolderKind::Home;
        }
        if path.parent() != Some(home) {
            return FolderKind::Plain;
        }
        match path.file_name().map(|n| n.to_string_lossy().into_owned()).as_deref() {
            Some("Desktop") => FolderKind::Desktop,
            Some("Documents" | "Dokumen") => FolderKind::Documents,
            Some("Downloads" | "Unduhan") => FolderKind::Downloads,
            Some("Music" | "Musik") => FolderKind::Music,
            Some("Pictures" | "Gambar") => FolderKind::Pictures,
            Some("Videos" | "Video") => FolderKind::Videos,
            Some("Projects" | "Proyek") => FolderKind::Projects,
            _ => FolderKind::Plain,
        }
    }

    pub fn glyph_path(self) -> Option<&'static str> {
        Some(match self {
            FolderKind::Plain => return None,
            FolderKind::Home => "glyphs/home.svg",
            FolderKind::Desktop => "glyphs/desktop.svg",
            FolderKind::Documents => "glyphs/document.svg",
            FolderKind::Downloads => "glyphs/download.svg",
            FolderKind::Music => "glyphs/music.svg",
            FolderKind::Pictures => "glyphs/image.svg",
            FolderKind::Videos => "glyphs/video.svg",
            FolderKind::Projects => "glyphs/code.svg",
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StatusBadge {
    Symlink, Locked, Hidden, Broken,
}

impl StatusBadge {
    /// Prioritas: Broken > Locked > Symlink > Hidden.
    pub fn resolve(broken: bool, locked: bool, symlink: bool, hidden: bool) -> Option<Self> {
        if broken { Some(StatusBadge::Broken) }
        else if locked { Some(StatusBadge::Locked) }
        else if symlink { Some(StatusBadge::Symlink) }
        else if hidden { Some(StatusBadge::Hidden) }
        else { None }
    }

    fn glyph_path(self) -> &'static str {
        match self {
            StatusBadge::Symlink => "glyphs/symlink.svg",
            StatusBadge::Locked => "glyphs/lock.svg",
            StatusBadge::Hidden => "glyphs/eye-off.svg",
            StatusBadge::Broken => "glyphs/warning.svg",
        }
    }

    fn ring(self) -> Rgba {
        match self {
            StatusBadge::Broken => p::coral(),
            StatusBadge::Hidden => p::border_subtle(),
            _ => p::azure(),
        }
    }

    fn glyph_color(self) -> Rgba {
        match self {
            StatusBadge::Broken => p::coral(),
            StatusBadge::Hidden => p::slate(),
            _ => p::cobalt(),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FileCategory {
    Generic, Text, Pdf, Code, Archive, Image, Audio, Video, Model3D,
    Document, Spreadsheet, Presentation,
}

impl FileCategory {
    pub fn from_extension(ext: &str) -> Self {
        match ext.to_ascii_lowercase().as_str() {
            "txt" | "md" | "markdown" | "log" | "csv" | "toml" | "yaml" | "yml"
            | "ini" | "cfg" | "conf" => FileCategory::Text,
            "pdf" => FileCategory::Pdf,
            "doc" | "docx" | "odt" | "rtf" => FileCategory::Document,
            "xls" | "xlsx" | "ods" => FileCategory::Spreadsheet,
            "ppt" | "pptx" | "odp" => FileCategory::Presentation,
            "rs" | "ts" | "tsx" | "js" | "jsx" | "py" | "go" | "c" | "cpp" | "h"
            | "hpp" | "json" | "html" | "css" | "sh" | "sql" | "lua" | "zig"
            | "javascript" | "typescript" | "python" => FileCategory::Code,
            "zip" | "tar" | "gz" | "xz" | "7z" | "rar" | "zst" | "bz2" => FileCategory::Archive,
            "png" | "jpg" | "jpeg" | "webp" | "svg" | "gif" | "bmp" | "ico"
            | "avif" => FileCategory::Image,
            "mp3" | "wav" | "flac" | "ogg" | "m4a" | "aac" | "opus" => FileCategory::Audio,
            "mp4" | "mkv" | "webm" | "mov" | "avi" | "wmv" => FileCategory::Video,
            "fbx" | "obj" | "gltf" | "glb" | "blend" | "stl" | "dae" => FileCategory::Model3D,
            _ => FileCategory::Generic,
        }
    }

    pub fn accent(self) -> Rgba {
        match self {
            FileCategory::Generic | FileCategory::Text => p::slate(),
            FileCategory::Pdf => rgb(0xef4444),
            FileCategory::Code => p::azure(),
            FileCategory::Archive => rgb(0xf59e0b),
            FileCategory::Image => rgb(0x0ea5e9),
            FileCategory::Audio => rgb(0x8b5cf6),
            FileCategory::Video => rgb(0xec4899),
            FileCategory::Model3D => rgb(0x10b981),
            FileCategory::Document => rgb(0x2b579a),
            FileCategory::Spreadsheet => rgb(0x217346),
            FileCategory::Presentation => rgb(0xd24726),
        }
    }

    pub fn glyph_color(self) -> Rgba {
        match self {
            FileCategory::Generic => rgb(0x94a3b8),
            FileCategory::Text => rgb(0x94a3b8),
            FileCategory::Pdf => rgb(0xf87171),
            other => other.accent(),
        }
    }

    fn glyph_path(self) -> Option<&'static str> {
        Some(match self {
            FileCategory::Generic => return None,
            FileCategory::Text => "glyphs/text-lines.svg",
            FileCategory::Pdf => "glyphs/document.svg",
            FileCategory::Code => "glyphs/code-slash.svg",
            FileCategory::Archive => "glyphs/archive-zip.svg",
            FileCategory::Image => "glyphs/image.svg",
            FileCategory::Audio => "glyphs/waveform.svg",
            FileCategory::Video => "glyphs/video.svg",
            FileCategory::Model3D => "glyphs/cube-3d.svg",
            FileCategory::Document | FileCategory::Spreadsheet
            | FileCategory::Presentation => "glyphs/document.svg",
        })
    }
}

pub fn badge_label_for_extension(ext: &str) -> Option<String> {
    let lower = ext.to_ascii_lowercase();
    if FileCategory::from_extension(&lower) == FileCategory::Generic {
        return None;
    }
    let label = match lower.as_str() {
        "markdown" => "MD",
        "javascript" => "JS",
        "typescript" => "TS",
        "python" => "PY",
        "jpeg" => "JPG",
        "blend" => "BLND",
        "tiled-project" | "tiled-session" => "TLD",
        other => return Some(other.to_ascii_uppercase().chars().take(4).collect()),
    };
    Some(label.to_string())
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NeoTag {
    Penting, Kerja, Selesai, Arsip,
}

impl NeoTag {
    pub const ALL: [NeoTag; 4] = [NeoTag::Penting, NeoTag::Kerja, NeoTag::Selesai, NeoTag::Arsip];

    pub fn label(self) -> &'static str {
        match self {
            NeoTag::Penting => "Penting",
            NeoTag::Kerja => "Kerja",
            NeoTag::Selesai => "Selesai",
            NeoTag::Arsip => "Arsip",
        }
    }


    pub fn dot_color(self) -> Rgba {
        match self {
            NeoTag::Penting => rgb(0xdc2626),
            NeoTag::Kerja => rgb(0xd97706),
            NeoTag::Selesai => rgb(0x16a34a),
            NeoTag::Arsip => rgb(0x7c3aed),
        }
    }

    pub fn bg_color(self) -> Rgba {
        match self {
            NeoTag::Penting => rgb(0xfee2e2),
            NeoTag::Kerja => rgb(0xfef3c7),
            NeoTag::Selesai => rgb(0xd1fae5),
            NeoTag::Arsip => rgb(0xede9fe),
        }
    }

    pub fn text_color(self) -> Rgba {
        match self {
            NeoTag::Penting => rgb(0xb91c1c),
            NeoTag::Kerja => rgb(0xb45309),
            NeoTag::Selesai => rgb(0x047857),
            NeoTag::Arsip => rgb(0x6d28d9),
        }
    }
}

fn layer(path: &'static str, color: Rgba) -> impl IntoElement {
    svg().path(path).absolute().inset_0().size_full().text_color(color)
}

fn badge_circle(glyph: &'static str, ring: Rgba, glyph_color: Rgba, height: f32, halo_bg: Rgba) -> Div {
    if glyph == "glyphs/symlink.svg" {
        return div()
            .absolute().right(px(-2.)).bottom(px(-2.))
            .size(px(16.)).rounded_full().bg(rgb(theme().accent))
            .flex().items_center().justify_center()
            .child(svg().path(glyph).size(px(10.)).text_color(p::white()));
    }
    let size = (height * 0.48).max(16.);
    let glyph_size = (size * 0.56).max(9.);
    div()
        .absolute().right(px(-4.)).bottom(px(-4.))
        .size(px(size)).rounded_full()
        .bg(halo_bg)
        .flex().items_center().justify_center()
        .child(
            div().size(px(size - 4.)).rounded_full().bg(rgb(theme().card))
                .border_2().border_color(ring)
                .flex().items_center().justify_center()
                .child(svg().path(glyph).size(px(glyph_size)).text_color(glyph_color)),
        )
}

pub fn neo_folder_icon(
    _kind: FolderKind,
    is_hidden: bool,
    status: Option<StatusBadge>,
    height: f32,
    halo_bg: Rgba,
) -> Div {
    // Preview v4 disetujui Bagus: folder hadap depan simple tanpa logo,
    // gradasi biru glossy (dua lapis + highlight), light terang dark dalam.
    let width = height * 64. / 56.;
    let badge = if height >= 26. {
        status.map(|status| badge_circle(status.glyph_path(), status.ring(), status.glyph_color(), height, halo_bg))
    } else { None };
    let dark = theme().dark;
    let back = if is_hidden { p::hidden_fill() } else if dark { rgb(0x1c7ed6) } else { rgb(0x38b6ff) };
    let front = if is_hidden { p::hidden_fill() } else if dark { rgb(0x1473d9) } else { rgb(0x1e90ff) };
    div()
        .relative().flex_none()
        .w(px(width)).h(px(height))
        .child(layer("folder/back-fill.svg", back))
        .child(layer("folder/front-fill.svg", front))
        // highlight glossy tepi atas panel depan + kilau separuh atas
        .child(div().absolute().left(px(width * 0.09)).right(px(width * 0.09))
            .top(px(height * 0.315)).h(px((height * 0.035).max(1.)))
            .rounded_full().bg(rgba(0xffffffb3)))
        .child(div().absolute().left(px(width * 0.0625)).right(px(width * 0.0625))
            .top(px(height * 0.304)).h(px(height * 0.30))
            .rounded(px(height * 0.07)).bg(rgba(if dark { 0xffffff14 } else { 0xffffff2e })))
        .when(is_hidden, |d| d.child(layer("folder/hidden-stroke.svg", p::hidden_stroke())))
        .children(badge)
}

pub fn neo_file_icon(
    category: FileCategory,
    ext_badge: Option<&str>,
    is_hidden: bool,
    status: Option<StatusBadge>,
    height: f32,
    halo_bg: Rgba,
) -> Div {
    // Preview v4: dokumen rounded lipat sudut, garis teks; light PUTIH
    // bersih, dark charcoal. Badge ekstensi kanan-bawah; panah hanya symlink.
    let width = height * 48. / 56.;
    let dark = theme().dark;
    let line = if dark { rgb(0x5a5a5e) } else { rgb(0xd9d2c0) };
    let lines = div().absolute().inset_0().flex().flex_col().items_center().justify_center()
        .gap(px(height * 0.09)).pb(px(height * 0.10))
        .child(div().w(px(width * 0.52)).h(px((height * 0.045).max(1.5))).rounded_full().bg(line))
        .child(div().w(px(width * 0.52)).h(px((height * 0.045).max(1.5))).rounded_full().bg(line))
        .child(div().w(px(width * 0.36)).h(px((height * 0.045).max(1.5))).rounded_full().bg(line));
    div()
        .relative().flex_none()
        .w(px(width)).h(px(height))
        .child(layer("file/fill.svg",
            if is_hidden { p::hidden_fill() } else if dark { rgb(0x2c2c2e) } else { p::white() }))
        .child(layer("file/fold-fill.svg",
            if dark { rgb(0x3a3a3c) } else { rgb(0xe8e2d4) }))
        .child(layer("file/stroke.svg",
            if is_hidden { p::hidden_stroke() } else if dark { rgb(0x48484a) } else { rgb(0xd8d2c4) }))
        .child(lines)
        .when(height >= 28. && status.is_none(), |d| match ext_badge {
            Some(ext) => d.child(
                div().absolute().right(px(-10.)).bottom(px(-4.))
                    .px(px(6.)).py(px(1.5)).rounded(px(6.))
                    .bg(category.accent())
                    .text_size(px((height * 0.19).round().max(9.)))
                    .font_weight(FontWeight::BOLD)
                    .text_color(p::white())
                    .child(ext.to_string()),
            ),
            None => d,
        })
        .when(height >= 26., |d| match status {
            Some(status) => d.child(badge_circle(
                status.glyph_path(), status.ring(), status.glyph_color(), height, halo_bg,
            )),
            None => d,
        })
}

pub fn neo_image_thumbnail(source: PathBufSource, height: f32) -> Div {
    // One consistent frame in both themes: theme card + outline hairline,
    // padding/radius scale with size (list 22px vs grid 44px).
    let width = height * 64. / 50.;
    let pad = (height * 0.055).clamp(1., 2.5);
    let radius = (height * 0.18).clamp(4., 8.);
    div()
        .flex_none().w(px(width)).h(px(height))
        .bg(rgb(theme().card)).p(px(pad)).rounded(px(radius))
        .border_1().border_color(rgb(theme().outline))
        .child(
            div().size_full().rounded(px((radius - pad).max(2.))).overflow_hidden()
                .child(img(source.0).size_full().object_fit(ObjectFit::Cover)),
        )
}

/// Pembungkus path thumbnail agar signature tetap ringkas.
pub struct PathBufSource(pub std::path::PathBuf);

pub fn neo_tag_chip(tag: NeoTag, active: bool) -> Div {
    div()
        .flex().items_center().gap(px(6.)).px(px(10.)).py(px(3.))
        .rounded_full()
        .when(active, |d| d.bg(tag.bg_color()).border_1().border_color(tag.dot_color()))
        .when(!active, |d| d.bg(rgb(theme().card)).border_1().border_color(rgb(theme().outline)))
        .child(div().size(px(8.)).rounded_full().bg(tag.dot_color()))
        .child(
            div().text_size(px(12.)).font_weight(FontWeight::MEDIUM)
                .text_color(if active { tag.text_color() } else { rgb(theme().text) })
                .child(tag.label()),
        )
}

