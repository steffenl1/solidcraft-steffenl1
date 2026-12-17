# Screenshots

Pictures for pull requests to tangency-labs/solidcraft, linked from their descriptions.
This branch is never part of a pull request. Each folder is named after its issue.

- `23449/`: a section view of a stepped bore, before (`23449-main-section.png`) and after
  (`23449-fix-section.png`) the fix in tangency-labs/solidcraft#23528.
- `23812/`: a Frame Member frame with a panel extruded to a tube face, before and after the frame sketch is
  resized, on main (`main-23812-*`) and with the fix in tangency-labs/solidcraft#23960 (`branch-23812-*`).
- `6560/`: the selected edges' length for tangency-labs/solidcraft#6913. Current (`qm-*`): in the quick
  measurement, one edge, two edges with their total, a circle's rim, and nothing with it off. Earlier
  (`rework-*`): the separate readout and its Preferences setting, since removed.
- `26624/`: a part held on another part's top face by a Mate, its body moved 11.5 mm along X with Move/Copy:
  the parts before the move (`main-26624-1-mated.png`), after OK on main, where it snaps back
  (`main-26624-2-after-ok.png`), and after OK with the fix in tangency-labs/solidcraft#26672
  (`branch-26624-2-after-ok.png`).
- `26882/`: the issue's FreeCAD file (20 one-millimetre squares in one sketch, no Pad, saved without the
  sketch's internal faces) opened with File > Open's flow (`ui.file`): on main the open fails with
  "STEP import: no bodies (the file has no solids)" (`main-26882-0-open-refused.png`) and leaves an empty
  design (`main-26882-1-after-open.png`); with the fix in tangency-labs/solidcraft#26887 the sketch comes in
  with the warning "the file has no solids, so only its sketches were imported" (`branch-26882-0-open-warning.png`),
  in the file's component (`branch-26882-1-sketch-in-browser.png`).
- `33732/`: a 60 x 40 x 20 mm box with a finished rectangle sketch on its top face, SolidWorks navigation, the
  sketch's profile picked by a click. Main: no Normal to Selection row (`before-1-menu.png`), and Ctrl+8 is refused
  (`before-2-result.png`). With the fix in tangency-labs/solidcraft#33779: the row (`after-1-menu.png`), the view
  after it (`after-2-result.png`), and the menu in an 800 x 500 window (`after-3-small.png`).
- `27764/`: a Boundary Fill (orange) made in the component Half from a 20 mm cube and a plane of the root, after
  Half was moved 50 mm along X: on main the fill stays in the cube (`main-27764-bf-moved.png`), with the fix in
  tangency-labs/solidcraft#33766 it moves with its component (`branch-27764-bf-moved.png`).
- `33751/`: opening `page.html`: on main the message ends with an unrelated HDR error (`main-33751-html-open.png`), with
  the fix in tangency-labs/solidcraft#33785 it ends after the advice (`branch-33751-html-open.png`).
