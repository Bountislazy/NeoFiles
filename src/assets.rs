//! Asset source Neo: subset ikon Lucide (GPUI Kit) + ikon kustom Neo
//! yang di-embed dari assets/icons/.

use std::borrow::Cow;

use gpui_kit::{AssetSource, Result, SharedString};

gpui_kit::assets::icon_assets!(LucideAssets, [
    AppWindow, Archive, ArrowDown, ArrowUp, ArrowUpDown, ArrowUpRight,
    Bookmark, Check, ChevronDown, ChevronLeft, ChevronRight, CircleArrowDown, CircleX,
    Clapperboard, ClipboardPaste, Clock, Code, Copy, Eject, Ellipsis,
    Eye, EyeOff, File, FileCode, FileText, Film, Folder, FolderOpen,
    FolderPlus, FolderSearch, Globe, HardDrive, Hash, House, Image, Info, LayoutGrid,
    CopyPlus, Link, Link2, List, Loader, Minus, Monitor, Music, PackageOpen, PanelLeft, PanelRight, Pin,
    Moon, Palette, Pencil, PencilRuler, Plus, RefreshCw, Scissors, Search, Settings, Square, SquareCheck,
    SquarePlus, Tag, Terminal, Trash, TriangleAlert, Type, Undo2, Usb, X, Zap
]);

macro_rules! neo_icon {
    ($path:literal) => {
        ($path, include_bytes!(concat!("../assets/icons/", $path)) as &[u8])
    };
}

const NEO_ICONS: &[(&str, &[u8])] = &[
    neo_icon!("folder/back-fill.svg"),
    neo_icon!("folder/front-fill.svg"),
    neo_icon!("folder/stroke.svg"),
    neo_icon!("folder/hidden-stroke.svg"),
    neo_icon!("file/fill.svg"),
    neo_icon!("file/fold-fill.svg"),
    neo_icon!("file/stroke.svg"),
    neo_icon!("glyphs/home.svg"),
    neo_icon!("glyphs/desktop.svg"),
    neo_icon!("glyphs/document.svg"),
    neo_icon!("glyphs/download.svg"),
    neo_icon!("glyphs/music.svg"),
    neo_icon!("glyphs/image.svg"),
    neo_icon!("glyphs/video.svg"),
    neo_icon!("glyphs/code.svg"),
    neo_icon!("glyphs/code-slash.svg"),
    neo_icon!("glyphs/symlink.svg"),
    neo_icon!("glyphs/lock.svg"),
    neo_icon!("glyphs/eye-off.svg"),
    neo_icon!("glyphs/warning.svg"),
    neo_icon!("glyphs/text-lines.svg"),
    neo_icon!("glyphs/archive-zip.svg"),
    neo_icon!("glyphs/waveform.svg"),
    neo_icon!("glyphs/cube-3d.svg"),
];

#[derive(Clone, Copy, Debug, Default)]
pub struct NeoAssets;

impl AssetSource for NeoAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if let Some((_, bytes)) = NEO_ICONS.iter().find(|(name, _)| *name == path) {
            return Ok(Some(Cow::Borrowed(bytes)));
        }
        LucideAssets.load(path)
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let mut out: Vec<SharedString> = NEO_ICONS
            .iter()
            .map(|(name, _)| *name)
            .filter(|name| name.starts_with(path))
            .map(Into::into)
            .collect();
        out.extend(LucideAssets.list(path)?);
        Ok(out)
    }
}
