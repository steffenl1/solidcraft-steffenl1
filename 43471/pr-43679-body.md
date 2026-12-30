<!-- claude-projects-attribution: {"github_login":"steffenl1"} -->
_Requested by **Steffen** · [project thread](https://claude.ai/code/project/chan_01JEBpzM1BC4cLnJcAHPS9xk?thread=cmsg_01JEBpzM1BC4cLnJcAHPS9xkJJjEbczwY6QirEDtAuMDq8)_

Fixes #43471

## What was wrong

The mesher turns a part's exact faces into triangles for the view, for STL export and for the kernel's own soundness check. A ball joined to a cylinder could lose a face in a coarse mesh. The two cases in the issue have two different causes, both in `solidcore-tess`, both about the ball's pole.

**Case 1: a face missing at Coarse, and `Body::validity` calling a sound body unsound** (cylinder along X, radius 13.7, 3 long; ball of radius 7.78). The ball's top pole is 0.03 mm outside the cylinder wall, so the edge where the two meet passes 0.04 mm from the pole. In 3D that edge is short (about 1.7 mm) and nearly straight, so at coarse sizes it gets no node between its ends. In the face's (u, v), though, it sweeps half way round the pole: one step from u = 0 to u = 0.503. Whether a loop winds round a closed direction (`seam::drift`) takes each step between two nodes the short way round. That is the way the pcurve runs only when the step is under half a period. Here the short way is −0.497, so the loop counted as going once round the sphere, and the face was left out ("boundary winds around the surface"). At Normal and finer the edge has nodes, so no step is that long.

**Case 2: a coarse STL export refused** (cylinder along Z, radius 43.5, 44.5 high; ball of radius 7 poking 1.2 mm out of the top). The ball's face above the top is a small cap: its circle, then the seam up to the pole and back. At chords of 0.5 mm and up the seam (sag 0.31 mm) gets no node, so the pole's ring, drawn straight in (u, v) between the nodes either side of the pole, runs along the circle itself. The rest of the face then has no area ("triangulation does not follow the boundary"). The check added for the whole cone of #35859, `ring_on_boundary`, catches exactly this, but only when that stretch is one straight edge. Here the circle is two edges, split at a vertex, and the other test (`ring_off_boundary`) misreads it because the circle's nodes lie a rounding off the ring's line (v …256 against …258 at the seam).

## What changed

1. **Edge nodes keep every step under half a period** (`split_half_period_steps` in `mesher/mod.rs`). After the edges are sampled, any edge whose nodes are half a period or more apart in a closed parameter of a face it bounds (read from that face's pcurve) has those segments halved on its curve until none is. This is the condition for unwrapping a sampled phase (K. Itoh, "Analysis of the phase unwrapping algorithm", Applied Optics 21 (1982) 2470): with every step under half a period, taking each step the short way gives the true winding, so `seam::drift` and the seam cut are right by construction. The new nodes are on the edge's curve and shared by both faces, as all edge nodes are. Bounded by `MAX_STEP_HALVINGS` and the edge's node budget.
2. **A pole's ring on a run of straight edges** (`ring_on_boundary`). Each straight edge use now records the parameter line its pcurve lies on, read bit for bit from its two points (`Line::on`). A chain of several straight uses end to end on one parameter line counts as one straight side, as one use did before. The face then takes the remedy the cone already gets: the pole's two sides are split and the face is planned again, so the ring passes inside. Domain triangulations must not run onto the degenerate (pole) curve of a parametric surface (C. Bajaj, A. Royappa, triangulation of rational parametric surfaces); this keeps that true however the boundary is split into edges.

Commits: the failing tests and their two frozen bodies first, then one commit per cause.

## Evidence

- New tests in `solidcore-tess/src/mesher/mesh_tests.rs`, both failing on main:
  - `a_ball_joined_to_a_short_cylinder_is_planned_whole_when_coarse`: all 6 faces planned at the validity check's chord (1/100 of the size), at Coarse (3/1000, 30°) and at Normal.
  - `a_ball_joined_into_a_cylinders_top_meshes_at_coarse_chords`: meshes closed at chords 0.2, 0.5, 1 and 2 mm.
- The two bodies are frozen from SolidCraft's kernel (`tests/data/issue_43471_*.json.gz`, recorded in `generate_fixtures.rs.txt`).
- Before (Coarse with face 4 missing; chord 0.2; face 4's loop in (u, v) with the closing step):
  ![case 1 before](https://raw.githubusercontent.com/steffenl1/solidcraft-steffenl1/a1cb35ab01/43471/case1-coarse-vs-fine-before.png)
  ![case 2 before](https://raw.githubusercontent.com/steffenl1/solidcraft-steffenl1/a1cb35ab01/43471/case2-coarse-export-before.png)
- After:
  ![case 1 after](https://raw.githubusercontent.com/steffenl1/solidcraft-steffenl1/e3d8f07768/43471/case1-coarse-after.png)
  ![case 2 after](https://raw.githubusercontent.com/steffenl1/solidcraft-steffenl1/e3d8f07768/43471/case2-coarse-export-after.png)

Results change: no. No goldens unit or kernel case runs `solidcore-tess`; a mesh changes only where an edge's nodes were half a period apart on a closed face, or a pole's ring lay on a run of straight edges, both of which refused or dropped a face before.
Test change: `a_cones_pole_ring_on_its_circles_pcurve_splits_the_seam` builds its `lines` as `Line`s (the type `Boundary::lines` now has); its inputs and checks are unchanged.
Changes a default: no

## Related

- #41709 (open) also changes pole-ring handling in `mesher/mod.rs`: it moves a ring off a boundary node that lands inside it after shaping (`ring_off_boundary`, `into_pole`). This PR changes neither function: it touches `ring_on_boundary` and adds the edge pass, so the two don't overlap.
- #24664 (drill-point cones, same message): it has the shape of case 2 (a cone's apex as the pole, its circle possibly split into edges), but there is no file to test it on here, so this PR does not claim it.

## Validation

- `cargo test -p solidcore-tess --release`: 222 passed, 2 ignored (lib), and its integration tests (6 + 1) pass.
- Each commit alone: with the first fix only, the case 1 test passes and the case 2 test still fails; with both, both pass.
- `cargo clippy -p solidcore-tess --all-targets -- -D warnings` and `cargo fmt --all --check`: clean.
- `cargo xtask ci` on 7f9be72530 (on main 17ae97e631): all 23 gates pass. Tests: 51615 run, 51602 pass, 355 skipped; the 13 that fail are the ones already failing on main (the known-failing list: 3 corner-blend tests in kernel-solidcore, 9 `sheet_3d_first` tests and `fillet_fit_taper_closes_to_a_point` in engine), so no regression.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
