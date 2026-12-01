# Alexander

A desktop studio for the film and print simulation of `twb2.py`. Open any number of
photos, choose some, and give them the look of the pictures in *The Timeless Way of
Building* with every knob of the command-line tool live on screen. The simulation runs on
the GPU; the app is written in Rust with egui and wgpu and is meant for macOS, though it
also builds and runs on Linux.

## Build and run

Needs a current stable Rust toolchain.

```bash
cd studio
cargo run --release                      # an empty studio
cargo run --release -- ~/Pictures/trip   # photos or folders to open at launch
```

The release build is the one to judge speed by; the debug build optimises dependencies
but not the app. The macOS bundle is made by the scripts in `macos/`.

## Working in it

Open photos with Open… (⌘O), by dropping files or folders on the window or on the Dock
icon, with Open With in the Finder, or by naming them on the command line. On macOS, Open from Photos… (⇧⌘O) shows the system's Photos
picker, with the library's albums and search, and takes any number of photos. The picker
hands each photo over in its original format for a moment only, so the app copies it to
`~/Library/Caches/studio.alexander.app/Photos`, in a folder per photo. The same photo
picked again lands in the same place and opens once. Exports of these copies go to
Pictures unless another folder is chosen. Beside the Open buttons a bar counts the photos
copied from Photos and then the photos opened, until all of them are in. The library shows every photo; click to select, ⌘-click to add
or remove one, ⇧-click to select a run. The panel on the right edits the look of every
selected photo at once. Every photo has a look, which starts as the default.
Moving a knob changes that knob on all selected photos and leaves their other knobs as
they are, so photos can share some settings and differ in others. The histogram at the
top of the panel counts the tones of the focused photo as it is shown, from its 640 px
copy. The triangle in each of its top corners lights when shadows or highlights clip to
pure black or white; clicking either, or J, marks those values in Survey and Detail,
highlights red and shadows blue.

A rail of tools runs down the window's right edge, as in Lightroom. Edit shows the knobs in
the panel and Crop the crop; clicking the tool the panel shows hides the panel. Reference
shows the reference or hides it.

The library is remembered between launches: its photos with their looks, virtual copies
and stars, the selection, the view, the thumbnail size, whether thumbnails are filled and
what Before compares with. The app writes it to
`~/Library/Application Support/studio.alexander.app/library.json` (on Linux,
`~/.local/share/alexander-studio`) at most once a second while it changes and when it
quits, and opens the photos again from their files at the next launch. A photo whose file
has gone shows as an empty tile with a mark, its error in the tooltip.

A look is a set of numbers and nothing else. Every render, on screen or exported, starts
again from the original file, so changing a look never processes a processed picture.

Three views, named as in Lightroom: Grid, all photos (G); Survey, the selected photos side
by side (N); and Detail, one photo large (E, Return, or double-click). Survey and Detail
have a filmstrip. As in Lightroom, a click there on a selected photo shows that photo and
leaves the selection as it is, and a click on any other photo selects it alone. The bar
under the view counts the photos and the selection, names the
focused photo, holds the compare switches, and holds the view's own settings: in Grid
and Survey, Fit or Fill, and in Grid the thumbnail size; in Detail the zoom. Fit shows
each thumbnail, in the grid and the filmstrip, whole inside its cell; Fill covers the cell
with it and cuts off what is over. Survey always shows its photos whole.

A cell names its photo. A star marks the photos worth keeping. It shows in the top-right corner of a starred photo's
cell, and under the pointer in that corner of any other, where a click stars that photo
alone. In Detail the star in the bar under the photo, or S, stars the photo shown.
Starred Only at the left of the bar shows only the starred photos; the arrow keys, ⇧-click and
Select All then go through those alone. Opening photos shows every photo again.

Sort, beside Starred Only and under View in the menu bar, orders the photos in every view.
Manual, the default, is the order the photos were opened in, with new photos at the end.
In that order, dragging photos in the grid or the filmstrip moves the selected ones to the
gap a line marks, and undo puts them back. Dragging to an edge of the view scrolls it, and
Esc leaves the photos where they were. Date Created goes by when a photo was taken, read
from the camera's record in its file, or else by the date of the file. Date Edited goes by
when its look last changed, so a photo moves as soon as it is edited. Date Imported goes
by when it was opened here. Each runs Newest First or Oldest First. The directions and a
manual order made by dragging are those of an album in Photos, where photos kept sorted
cannot be dragged either. Lightroom changes to its Custom Order when photos are dragged.

Before (`\`) shows the photo itself in place of its render. Split (Y) shows both, in
Survey and Detail, with the photo itself left of a divider and the render right of it. Drag
the divider to move it, double-click it to put it back in the middle, and press Swap to
put the photo itself on the right. Moving the divider draws the picture again without
rendering it again. Default Look (`⇧\`), in the bar while comparing, compares with the
Default preset instead: Before and Split show each photo as the Default preset renders
it, to see what the look changes.

A virtual copy is a second entry for the same file with a look of its own, so that two
looks of one photo can stand side by side in Survey. It follows its photo in the library
and is named for it, as in "IMG_1414.jpeg · Copy 1". Opening an export of a photo already
in the library shows its look on the copy that has it, on the photo when the photo still
has the default look, or else on a new virtual copy.

The reference (⇧R, or Reference in the rail; as Lightroom's Reference View) shows a picture
to work against, such as a scanned page of the book, beside the photo being edited. Its
pictures are the ones in the app's data folder under `References`, in order of their
names, and it goes through them with ‹ and ›. Add…, or dropping pictures on its own
window, copies pictures there; right-clicking the picture shows it in the Finder or moves
it to the Trash. Pictures are shown at full size: it zooms and moves as Detail does, by
pinching, scrolling, clicking and dragging. It floats over the main window, where it can be moved, resized and
closed, or Pop Out puts it in a window of its own, which can stand anywhere, on another
screen too.

Right-clicking a photo opens a menu of what can be done to it: open it in Detail, show
it in the Finder, copy its file path, copy its finished picture as an image, make a
virtual copy, star it, copy, paste or reset its look, export it, or remove it from the
library. As in the Finder, a photo outside the selection becomes the selection first, so
the commands act on every photo selected. Copy Image copies the photo clicked at the size
of its simulation grid, cut to the picture inside its border when the look strips it.

On macOS the menu bar holds every command with its key: File (with Open Recent, the
folders photos were opened from lately), Edit, Photo, View and Window. Keys with ⌘ go to
the menu; plain keys go to the window, which leaves them to text being typed.

| Keys | Does |
| --- | --- |
| ⌘O | Open photos |
| ⇧⌘O | Open from the Photos library (macOS) |
| ⇧⌘E | Export the selected photos |
| G / N / E or Return | Grid / Survey / Detail |
| Esc | Put the test strip away, or with none shown go back to the grid |
| Arrow keys | Next or previous photo, among the selected photos in Survey and, with more than one selected, in Detail; ⇧ extends the selection in the library |
| ⌘A / ⌘D | Select all / none |
| Delete or Backspace | Remove from the library (the file stays on disk; ⌘Z puts it back) |
| S | Star the selection, or in Detail the photo shown, or take the stars away |
| ⌘' | Make a virtual copy of each selected photo |
| ⌘R | Show the selected photos in the Finder |
| ⇧R | Show or hide the reference |
| \\ | Before |
| ⇧\\ | Compare with the default look in place of the photo itself |
| Y | Split before and after |
| J | Mark clipped highlights red and clipped shadows blue |
| T | Put the setting under the pointer on the test strip, or take it off |
| R | Crop the focused photo; Return or R again keeps the crop, Esc leaves it |
| Space and drag | Detail, at Fit: slide a cropped photo under its crop |
| ⇧⌘C / ⇧⌘V | Copy and paste a look |
| ⇧⌘R | Reset the film settings of the selection to the defaults |
| ⌘Z / ⇧⌘Z | Undo and redo changes to looks |
| Z, or click | Detail: fit, or 100% about the point clicked |
| ⌘0 / ⌘1 | Detail: fit / 100% |
| ⌘+ / ⌘− | Zoom in and out; in the library, larger and smaller thumbnails |
| Pinch, or scroll with ⌘ | Detail: zoom about the pointer. Crop: size the photo under the frame |
| Scroll or drag | Detail: move a zoomed photo |
| Tab | Show or hide the panel |

Border, in the Exposure section, deals with a uniform border round the picture, such as
the paper of a photographed print or letterbox bars, found when the photo is opened as
`twb2.py --frame` finds it. It shows only for a photo with such a border. Keep (the default) measures exposure and tones inside the
border and leaves it in the picture; Strip does the same and shows and exports only the
picture inside, in every view and thumbnail, without rendering again; Off does not look.

Crop (R, or Crop in the rail) works on one photo at a time, in Detail, and holds the panel
while it lasts. With several photos selected it crops the focused one and leaves the
others, and the selection, as they are. It shows a level frame at the middle of the view, as large as fits, with
the photo under it and the part outside the frame darkened. The frame stays in place and
the photo moves under it, as in Photos and Lightroom. Drag inside the frame to slide the
photo. Pinch, or scroll with ⌘, to make the photo larger or smaller about the pointer.
Drag a handle to size the frame: the photo lies still while the handle is held, and the
view centres on the frame again when the handle is let go. Dragging just outside a corner,
where the pointer becomes a curved arrow, turns the photo about the middle of the frame,
as does Straighten, up to 45° either way.
Moving to another photo in Detail gives the photo left its crop and goes on to crop the next. The frame
keeps the photo's own aspect unless another one is chosen, or Free, and never leaves the
photo, shrinking when a turn would take a corner off it. Return, R or Done keeps the crop
as one step undo takes back; Esc or Cancel leaves the photo as it was. The crop is part of
the look, so exports, thumbnails and the histogram show it, but presets and pasted looks
leave each photo's own crop alone, and Reset takes it away. A stripped border is a crop
of the picture inside it, at no angle.

A cropped photo also slides under its crop without opening Crop. In Detail, with the photo
at Fit, hold Space and drag. The photo moves as it does inside the frame in Crop, and undo
takes the whole drag back as one step. With the photo zoomed in, a drag moves the view and
the crop stays as it is.

Presets head the panel, closed until opened. Resting the pointer on one shows it on the
focused photo, with its description, and a click gives it to every selected photo, in one
step that undo takes back. Four come with the app: Default, Harder (grade 4.25 at print
exposure 0), Copied from a Page and Book Page (seen as a scan of the page). New Preset…
keeps the focused photo's look under a name and an optional description, as a look file
in the app's data folder under `Presets`; right-clicking one of these updates it with the
current look, renames it or changes its description, shows it in the Finder or deletes it.

The knobs are grouped as the process runs: Film, Exposure, Lens, Grain, Edge Effects
(switched on and off at its heading), Print and Reproduction. Film holds the simulation grid
beside Size, since the two together set how large the grain is in the frame when Grain
size is 0. Auto exposure
and the display value it places the median at share a row. Clicking a
heading opens or closes it. A setting off its default underlines its name under the
pointer, and clicking the name restores the default; double-clicking a slider does the
same. Holding ⌥ over a setting's name shows what it does and where its value comes from. A slider's value, shown to two decimals at most, can also be dragged or typed. Stock, Filter, Border, Tone and Finish are
rows of toggles; the full names of the stocks and finishes are in their tooltips. Tone sits at the end of Print as a colour swatch (pure black by default) followed by a Tint/Ink toggle: clicking the swatch opens a perceptual OKLCH wheel (as in Lightroom's Color Grading) with Hue and Chroma sliders, plus Lightness in Ink mode. Tint colours the midtones while keeping blacks black and whites white; Ink replaces black with the chosen colour and fades to paper white. Copy, Paste and Reset sit under the knobs, and the
••• menu in the Presets heading, as in Lightroom's Presets panel, saves and loads looks as JSON and copies the look as `twb2.py` flags. In
Detail 100% means one pixel of the simulation grid to one pixel of the screen.

A test strip shows the focused photo in Detail under a run of values of a setting, as a
darkroom printer exposes a strip of paper in steps to choose an exposure by eye. Resting the
pointer on a slider's row shows a switch at the end of the setting's name. Clicking the
switch, or pressing T with the pointer on the row, puts the setting on the strip. The strip
then covers the photo with 25 patches, each a small picture of the photo, stepping through
the slider's range in reading order from the top left to the bottom right. Choosing a second
setting the same way makes a strip of two settings: the first steps across in five values
and the second steps down in five. Choosing another setting replaces the second. The switch
of a setting on the strip stays lit, with three marks in a row for the setting stepping
across and three in a column for the setting stepping down. Clicking it again, or T, takes
the setting off.

An outline marks the patch nearest the photo's current values. Resting the pointer on a
patch shows its values, and clicking the patch gives them to every selected photo, as one
step for undo. Double-clicking a patch gives its values and puts the strip away, as a double
click applies a profile and closes the browser in Lightroom's Profile Browser. Each patch
looks at the photo as Detail does. At Fit a patch shows the whole photo, for judging tones.
At 100% (Z, or ⌘1) a patch shows the middle of the view pixel for pixel, for judging grain
and softness, and scrolling or dragging moves every patch together.
Esc puts the strip away, as does leaving Detail. Choosing a setting for the strip from Grid
or Survey opens Detail. Grid, Minutes and Page size have no switch.

## Exports

Export (⇧⌘E) writes each selected photo to a folder of your choice as
`<name>-twb.jpg` or `.png`, adding a number when that name is taken. A source file is never
overwritten. As in `twb2.py` the picture is resized with Lanczos to the original's long
edge (or kept at the simulation grid, or a long edge of your choice), stored as 8-bit
greyscale when it is neutral, tagged as sRGB, with options for 16-bit PNG and JPEG at
quality 96 without chroma subsampling.

Every export records the original's path and the look as JSON inside the file: a PNG
iTXt chunk named `alexander-studio`, or a JPEG APP11 segment that starts with the same
name. Opening an export whose original is still where it was opens the original with
that look, ready to change; when the original has gone, the export opens as a photo of
its own. A record is not followed when its path is relative or names a picture of another
shape, so a file with a hand-made or stale record opens as itself. An export with its
border stripped has the shape of the picture inside the border, and is matched to it.
With Strip, the exported size follows the picture area: at the original's size it keeps
the resolution it had in the whole photo.

## How it relates to twb2.py

The knobs, their names, defaults and meaning are those of `twb2.py`; a look copied as
flags reproduces the picture on the command line, grain pattern aside (the GPU draws grain
from a different random source with the same statistics). Photos are read as
`load_linear` reads them: turned upright from their EXIF orientation, converted from an
embedded colour profile to sRGB, and resized with Lanczos in gamma space to the
simulation grid (`detail_px`, 2560 px on the long edge by default). The engine's renders
are held to the Python tool's by `tests/render.rs`.

Automatic exposure is measured once, when a photo is opened, on the photo resized to the
default simulation grid (2560 px), for each film and filter: the picture `twb2.py
--auto-ev` measures. Thumbnails and full renders use the same exposure. With another
`detail_px` the command line measures a slightly different picture, and the two can differ
by a few thousandths of a stop.

## Speed and memory

Every photo keeps a 640 px copy in memory. The copies of photos whose thumbnails need a
new render go to the GPU and are rendered through the same engine; since the simulation
works in physical units, a thumbnail is a faithful miniature. Photos shown large also get
their full grid on the GPU. Both kinds are held in least-recently-used order under fixed
byte budgets (256 MB of thumbnails' photos, 1.2 GB of full grids, 192 MB of drawn
thumbnails); a thumbnail already drawn with the current look needs no GPU copy, and
uploads share the per-frame time budget with renders, so GPU memory follows what is being
rendered, not the size of the library or of the selection. Decoding, colour conversion,
resizing and encoding happen on worker threads. A file that cannot be read shows as an
empty tile with a mark; its error is in the tile's tooltip.

The engine keeps every stage of a render, and a change redoes only the stages after the
knob it touches: paper grade, for example, redoes the print and what follows, not the
negative. While a knob moves, the focused photo is rendered every frame and the other
visible photos catch up within a time budget per frame. A large picture shows the
thumbnail's render until its full grid has arrived.

## Tests

```bash
cargo test
cargo clippy --all-targets -- -D warnings
```

`tests/render.rs` compares GPU renders with `twb2.py` and checks that stages are reused,
`tests/borders.rs` that borders are found where `twb2.py` finds them and that a scene in a
mat renders as it does there, kept and stripped,
`tests/derived.rs` the curve mathematics, and `tests/library.rs` selection, looks, undo,
EXIF orientation and the round trip from an export back to its original. The export
encoder has unit tests in `src/export.rs`. Render tests are skipped on a machine without
a usable GPU.

Two environment variables help when checking the app without a person at it.
`STUDIO_TRACE=1` prints which stage each render of the focused photo started from, and
every sixty frames the time spent per frame and how many photos are on the GPU.
`STUDIO_SHOTS=<folder>` makes the app open the photos given on the command line, step
through its views, save a screenshot of each in that folder, export the selection there,
and quit.

## Known limits

- HEIC and camera raw files are read through `sips`, which ships with macOS, as a PNG
  that keeps the file's colour profile. Raw files come out as `sips` develops them.
- JPEG exports carry no embedded ICC profile; untagged JPEG is read as sRGB by browsers
  and photo apps, which is what the values are. PNG exports carry the sRGB chunk.
- Exporting reads each finished picture back from the GPU on the interface thread, so the
  window pauses for a moment per photo while an export runs.
- Speed has been measured only on a software GPU, where absolute numbers mean little.
