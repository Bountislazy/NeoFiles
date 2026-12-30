# Neo Files

File manager native Rust + GPUI dengan tampilan ala Finder.


## Fitur

- Grid & daftar virtualized, tab, bookmark, drive/mount, Terbaru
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
