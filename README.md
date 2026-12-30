# Neo Files

File manager native Rust + GPUI dengan tampilan ala Finder.


## Fitur

- Grid & daftar virtualized, tab, folder disematkan, drive/mount + storage terpakai/bebas, Terbaru
- Pohon struktur folder/berkas di sidebar, filter kategori, breadcrumb dropdown subfolder
- Analisis Disk (DiskTree) dan Asisten AI (API key OpenAI-compatible milik pengguna, di Pengaturan > AI)
- Copy/cut/paste, rename, trash + undo, drag-and-drop
- Thumbnail gambar/video, preview, Open With, properti
- Kompres/ekstrak arsip, sortir, pencarian rekursif
- Tag, single-instance, auto-refresh (inotify)
- Ikon folder/berkas SVG multi-layer

## Jalan

```sh
cargo run --release
cargo run --release -- ~/Documents
```

## Pasang sebagai default

```sh
cargo build --release
install -m755 target/release/neo ~/.local/bin/neo
cp neo.desktop ~/.local/share/applications/
xdg-mime default neo.desktop inode/directory
```
