<p align="center"><img src="assets/logo.svg" alt="michi-viewer" width="128"></p>

<h1 align="center">michi-viewer</h1>

<p align="center">An image viewer for Linux that draws on the CPU and needs no GPU drivers.</p>

<p align="center">
  <a href="https://github.com/michilinux/michi-viewer/releases"><img alt="Release" src="https://img.shields.io/github/v/release/michilinux/michi-viewer?include_prereleases&style=flat-square&labelColor=282828&color=FF9F43"></a>
  <a href="https://github.com/michilinux/michi-viewer/actions/workflows/ci.yml"><img alt="CI" src="https://img.shields.io/github/actions/workflow/status/michilinux/michi-viewer/ci.yml?style=flat-square&labelColor=282828&label=CI"></a>
  <img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-3A3A3A?style=flat-square&labelColor=282828">
  <img alt="Rust 1.88 or newer" src="https://img.shields.io/badge/rust-1.88%2B-3A3A3A?style=flat-square&labelColor=282828&logo=rust&logoColor=white">
</p>

michi-viewer is written in Rust with [Iced](https://iced.rs) and draws on the CPU (`tiny-skia`), so it needs no GPU
drivers. It is made for [Michi Linux](https://github.com/michilinux), with Michi Carbonfox colours, Ubuntu for the
interface, Fira Code for technical data, and support for Wayland and XDG.

<p align="center">
  <img src="docs/screenshots/viewer-exif.png" width="48%" alt="michi-viewer showing a JPEG with its file and EXIF data in the information card">
  <img src="docs/screenshots/viewer.png" width="48%" alt="michi-viewer showing a PNG with its file data in the information card">
</p>

## Features

- Opens PNG, JPEG, WebP, GIF, BMP and SVG. Animated GIF and WebP play.
- Shows an image at its real size, or fitted to the window if it is larger. Photos open turned the way their EXIF
  orientation says.
- The arrow keys step through the images in the same directory, in natural order, wrapping around at the ends.
- The wheel and `+`/`-` zoom, and dragging pans. `0` fits the image to the window (it can enlarge) and `1` shows the
  real size.
- `r` and `Shift+r` rotate a quarter turn, on screen only.
- `F11`, `Ctrl+Enter` or a double click toggle full screen, and `Esc` leaves it.
- `Ctrl+O` opens the file chooser.
- `I` opens a side panel with the file's name, format, dimensions, size and date. Under a separator it lists the EXIF
  data the file has: make, model, lens, capture date, exposure, aperture, ISO, focal length and location.
- Dropping a file on the window opens it. With several files, the first opens there and each of the others in a new
  window.

Drag and drop works only under X11, because winit, the window library Iced uses, has no drag and drop on Wayland.
On Wayland, start the viewer with `env -u WAYLAND_DISPLAY michi-viewer` to run it under XWayland.

Slideshow, thumbnails, editing and collection management are out of scope for now, and so are other formats.

## Install

From the [releases](https://github.com/michilinux/michi-viewer/releases) page, as an RPM, a deb, an AppImage or a
tarball. Or with the installer, which checks the download against `SHA256SUMS` before it copies anything:

    curl -fsSL https://github.com/michilinux/michi-viewer/releases/latest/download/install.sh | sh

It installs under `~/.local`. For the whole system: `... | sudo sh -s -- --prefix /usr/local`. To remove what it
installed, run the same command with `-s -- --uninstall` (and the same `--prefix`).

### Fonts

The viewer uses Ubuntu for the interface and Fira Code for technical data. Both are looked up by name through
fontconfig and nothing is bundled. On Fedora, Fira Code is the `fira-code-fonts` package. Without these fonts, the
system's sans-serif and monospace fonts take their place.

## Build and run

You need Rust 1.88 or newer, [`just`](https://github.com/casey/just), and a Wayland or X11 session.

    just run      # release build and start
    just dev      # debug build
    just check    # formatting, clippy with warnings as errors, and the tests
    just install  # to ~/.local

## License

MIT
