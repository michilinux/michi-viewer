<p align="center"><img src="assets/logo.svg" alt="michi-viewer" width="128"></p>

# michi-viewer

An image viewer for Linux, written in Rust with [Iced](https://iced.rs) and drawn on the CPU (`tiny-skia`), so it
needs no GPU drivers. Made for [Michi Linux](https://github.com/michilinux): Michi Carbonfox colours, Ubuntu for the
interface, Hack for technical data, Wayland and XDG.

Functionally it follows [qView](https://github.com/jurplel/qView); no code is taken from it.

**Status:** early. `michi-viewer <file>` shows one image, fit to the window; animated GIF and WebP play. The arrow keys step through the images beside it, in natural order, wrapping around at the ends. There is no zoom or other control yet.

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
