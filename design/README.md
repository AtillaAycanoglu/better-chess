# Better Chess: "dark arena" design, for building it

- `html/`: each screen's exact markup (positions, sizes, colours). Open any file in a browser; buttons and links work. Loads the font from Google Fonts.
- `png/`: a picture of each of the 14 screens.
- `pieces/`: the piece set as SVG. The game does not load these; the same shapes are in `crates/client/src/art.rs`.
- `looks/`: the three looks the owner chose from. Number 1, the dark arena, won.
- `source/`: the Python that first generated the screens. Kept for reference, it does not run from here. Edit `html/` directly.

The prototype follows this design. Where it differs on purpose is listed in [docs/status.md](../docs/status.md).
All in-game text is English. The game runs in a window, never fullscreen.

## Decided by the user
Rust; client window only, no fullscreen; English; modes: computer, friend, online; crowns earned by playing and bought with real money; this look. Everything else here is a proposal: the name "Crowns", prices, rewards, items, levels, times.

## Window and layout (base 1280x720, scale evenly to 1600x900 and 1920x1080)
- Window bar 36 px (#080612): minimize and close only. Top nav 72 px (y 36 to 108), content from y 108, side margins 40 px.
- Match screen has no top nav: board 624 px (78 px squares) at x 42, y 48; side panel x 704 to 1280: opponent strip y 36, height 148; move list; player strip; Offer draw and Resign at the bottom.
- Hard corners, flat colours, no gradients, glow or blur. White diagonal slash splits the red and blue sides.

## Colours
Background #0D0B1A · panel #17142B · panel border #3A3558 · line #2A2545 · text #F4F2FF · muted #C9C4E0 / #B4AECF
Red #FF3B57 (main button, text on it #1A0209) · red side #5E1030, dark #3A0A22, rim #8C1A40 · Ice #6FD8FF (selection) · blue side #123A6B, dark #0C2A52, rim #22609E · selected panel #16325A · gold #FFC94A, shade #D9962B · online green #8EE6A8

## Type
Saira Condensed (Google Fonts, SIL Open Font License). Page titles 900 italic 76 px; main button 900 italic 40 px (Play 52); nav 700 21 px; labels 700 to 800, 23 to 29 px; body 500 to 600, 16 to 21 px.

## Board and pieces
- Midnight #7C8CC4 / #2B3768 · Walnut #D0A878 / #7A4B2C · Crimson #D98A9A / #6B1A34
- Classic #F4F2FF / #14060F · Copper #F5A67A / #4A1F14 · Jade #B9EBB0 / #0F3B2A. White pieces have outline #10132B, black #D9DDF5, 2.6 units in a 100-unit box.
- King in check or mate: square #FF3B57. Last move: from-square in the effect colour at 45%, to-square at 100%. Selection and legal-move dots: ice.

## Effects (drawn as still frames; timings are suggestions, not yet tried)
- Spark, gold #FFC94A: tapering trail from start to target square, 16 pointed rays (alternating length, about 0.9 to 1.2 squares from the centre) bursting around the target.
- Ice Shatter, #BFEFFF: 9 diamond shards thrown outward plus small ones along the path.
- Ink Splash, #A45CFF: a blot over the target square with droplets back along the path.
- Capture (Match screen): the taken piece breaks into about 5 pieces with a red rim, plus small white, gold and red triangles.
- Suggested timing: move 160 ms ease-out, burst 350 ms, fragments 500 ms with gravity and fade, board shake 4 px for 120 ms on captures only.
- Settings: effects Full / Reduced (square highlight and short trail only) / Off, and a separate screen shake switch.

## Numbers used in the mockups
Start balance 650. Finish a match +10, win +25, first win of the day +50. Ice Shatter 400, Ink Splash 900, Copper 500, Jade 800, Walnut 300, Crimson 700. Computer levels: Pawn, Knight, Rook, Queen, King. Times: 3, 5, 10, 30 min (computer: no clock, 5, 10, 30).
Not decided: ratings, online server, real prices, whether resigning early earns crowns.
