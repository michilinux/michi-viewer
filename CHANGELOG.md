# Changelog

## Unreleased

## 0.2.0 - 2026-12-17

- Packaging: the application id is now `com.michilinux.MichiViewer`, after the michilinux.com domain. The desktop entry, the metainfo file and the icons take the new name.
- `F1` opens an About dialog with the version, a description, the license and the project link; `Esc`, the Close button or a click outside close it.
- Line icons in the information panel's rows, and in the empty and error states.
- The Michi Carbonfox light variant: the viewer follows the system's colour scheme, dark or light.
- The information panel is a floating card with rounded corners and a border, with uppercase labels in the faint colour; the zoom label has a border and shows its digits in Fira Code.
- Technical data uses Fira Code instead of Hack.
- Errors use the red of the Michi Linux palette (`#F87171`) instead of pink.

## 0.1.0 - 2026-12-11

- First release: an image viewer drawn on the CPU (Iced with tiny-skia, no GPU), packaged as tarball, deb, rpm and AppImage.
- Opens PNG, JPEG, WebP, GIF, BMP and SVG from the command line. Animated GIF and WebP play.
- Michi Carbonfox dark palette and the Ubuntu font, from the Michi Linux document.
- Arrows (left and up: previous, right and down: next) step through the images in the same directory, in natural order (`img2` before `img10`), and wrap around at the ends. The title shows the position.
- Zoom: the wheel (towards the cursor) and `+`/`-` zoom from 10 % to 1000 %, dragging pans, `0` fits to the window (it can enlarge) and `1` shows the real size. Every image opens at its real size, or fitted to the window if it is larger, and the zoom starts over with each one. The percentage shows in the lower right corner for five seconds after zooming with the wheel or `+`/`-`.
- Rotation: `r` turns the image a quarter clockwise and `Shift+r` a quarter back. It only changes how it looks, and starts over with each image.
- Full screen: `F11`, `Ctrl+Enter` or a double click toggle it, and `Esc` leaves it.
- Drag and drop: a dropped file opens in the window, with its directory to step through; if several are dropped together, the first opens here and each of the others in a new window. winit has no drag and drop on Wayland, so this works only under X11 (`env -u WAYLAND_DISPLAY michi-viewer`).
- Information: `I` opens a side panel on the right with the file's name, format, dimensions in pixels, size and modification date, in Hack. SVG has no pixel size, so it shows "Vector".
- EXIF: photos open turned the way their orientation says. The information panel shows, under a separator, the make, model, lens, capture date, exposure, aperture, ISO, focal length and location the image has, each in its own row, and nothing for what it lacks; an image without EXIF shows no separator.
- Open: `Ctrl+O` opens the desktop's file chooser, through the XDG portal, showing the supported images. The chosen file opens with its directory to step through. With no image open, the window says so.
- The desktop entry lists PNG, JPEG, WebP, GIF, BMP and SVG, so the viewer shows up in "Open with" and can be set as the default for them.
- The symbolic icon is installed with the package, for notifications and trays.
- The desktop entry passes one file per launch (`%f`), so selecting several images and choosing "Open with" opens each one in its own window.
- Real size (100 %, key `1`) is one picture pixel per screen pixel, also on a scaled screen.
