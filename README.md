<p align="center"><img src="assets/logo.svg" alt="michi-viewer" width="128"></p>

# michi-viewer

An image viewer for Linux, written in Rust with [Iced](https://iced.rs) and drawn on the CPU (`tiny-skia`), so it
needs no GPU drivers. Made for [Michi Linux](https://github.com/michilinux): Michi Carbonfox colours, Ubuntu for the
interface, Hack for technical data, Wayland and XDG.

Functionally it follows [qView](https://github.com/jurplel/qView); no code is taken from it.

**Status:** early. `michi-viewer <file>` shows one image at its real size, or fitted to the window if it is larger; animated GIF and WebP play. The arrow keys step through the images beside it, in natural order, wrapping around at the ends. The wheel and `+`/`-` zoom, dragging pans, `0` fits to the window (it can enlarge) and `1` is the real size. `r` and `Shift+r` rotate it a quarter, on screen only. `F11`, `Ctrl+Enter` or a double click toggle full screen, and `Esc` leaves it.
`Ctrl+O` opens the file chooser. `I` opens a side panel with the image's data: name, format, dimensions, size and date, and under a separator the EXIF data it has: make, model, lens, capture date, exposure, aperture, ISO, focal length and location. Photos open turned the way their EXIF orientation says.

Dropping a file on the window opens it, and with several files the first opens there and each of the others in a
new window. This works only under X11, because winit, the window library Iced uses, has no drag and drop on Wayland.
On Wayland, start it with `env -u WAYLAND_DISPLAY michi-viewer` to run under XWayland, where it works.

## Planned

Open images, step through the ones in the same directory by hand, zoom, fit to window, rotate, full screen,
drag and drop, keyboard shortcuts, and basic image data. Out of scope for now: slideshow, thumbnails, editing and
collection management. Formats: PNG, JPEG, WebP, GIF, BMP and SVG; others are out for now.

## Build and run

You need Rust 1.88 or newer, [`just`](https://github.com/casey/just), and a Wayland or X11 session.

    just run      # release build and start
    just dev      # debug build
    just check    # formatting, clippy with warnings as errors, and the tests
    just install  # to ~/.local

## License

MIT
