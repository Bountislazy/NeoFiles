#!/usr/bin/env python3
"""xdg-desktop-portal FileChooser backend memakai Neo sebagai picker.

OpenFile: opsi directory=true -> mode pilih folder (--picker-dir),
multiple=true -> boleh pilih banyak berkas (Ctrl+klik, tombol Pilih).
SaveFile: --picker-save + current_name sebagai nama awal.
SaveFiles: pilih folder tujuan, nama dari opsi files.
"""
import dbus, dbus.service, dbus.mainloop.glib, subprocess, os
from gi.repository import GLib
from urllib.parse import quote

dbus.mainloop.glib.DBusGMainLoop(set_as_default=True)
bus = dbus.SessionBus()
name = dbus.service.BusName("org.freedesktop.impl.portal.desktop.neo", bus)


def opt_str(options, key):
    if key in options:
        v = options[key]
        if isinstance(v, (bytes, bytearray)):
            return bytes(v).decode(errors="ignore").rstrip("\0")
        return str(v)
    return ""


def pick(start, directory=False, save=False, save_name=""):
    cmd = [os.path.expanduser("~/.local/bin/neo"), "--picker"]
    if directory:
        cmd.append("--picker-dir")
    if save:
        cmd.append("--picker-save")
        if save_name:
            cmd.append("--picker-name=" + save_name)
    if start:
        cmd.append(start)
    r = subprocess.run(cmd, capture_output=True, text=True)
    return [l.strip() for l in r.stdout.splitlines() if l.strip()]


def result(paths):
    if not paths:
        return (1, {})  # cancelled
    uris = dbus.Array(["file://" + quote(p) for p in paths], signature="s")
    return (0, {"uris": uris})


class FileChooser(dbus.service.Object):
    @dbus.service.method("org.freedesktop.impl.portal.FileChooser",
        in_signature="osssa{sv}", out_signature="ua{sv}")
    def OpenFile(self, handle, app_id, parent, title, options):
        start = opt_str(options, "current_folder")
        directory = bool(options.get("directory", False))
        paths = pick(start, directory=directory)
        if not directory and not bool(options.get("multiple", False)):
            paths = paths[:1]
        return result(paths)

    @dbus.service.method("org.freedesktop.impl.portal.FileChooser",
        in_signature="osssa{sv}", out_signature="ua{sv}")
    def SaveFile(self, handle, app_id, parent, title, options):
        start = opt_str(options, "current_folder")
        current_file = opt_str(options, "current_file")
        save_name = opt_str(options, "current_name")
        if current_file:
            start = os.path.dirname(current_file) or start
            save_name = save_name or os.path.basename(current_file)
        return result(pick(start, save=True, save_name=save_name)[:1])

    @dbus.service.method("org.freedesktop.impl.portal.FileChooser",
        in_signature="osssa{sv}", out_signature="ua{sv}")
    def SaveFiles(self, handle, app_id, parent, title, options):
        start = opt_str(options, "current_folder")
        names = []
        for item in options.get("files", []):
            names.append(bytes(item).decode(errors="ignore").rstrip("\0"))
        folders = pick(start, directory=True)
        if not folders:
            return (1, {})
        if not names:
            return result(folders[:1])
        return result([os.path.join(folders[0], n) for n in names])


obj = FileChooser(bus, "/org/freedesktop/portal/desktop")
GLib.MainLoop().run()
