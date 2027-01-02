//! Whether one plane curve is drawn along others, a hair off them, all the way: an outline that a
//! file holds twice, once for its fill and once for its line, with other splits and rounded numbers.

use cad_values::{Seg2, Vec2};

use crate::aabb2::Aabb2;
use crate::profile::Seg2Geom;
use crate::vec_geom::Vec2Geom;

/// How many points are looked at on each stretch of a curve that a chord within the tolerance of
/// it spans: the curve strays from its straight way between two of them by a sixteenth of that.
const POINTS: f64 = 4.0;

/// The fewest points looked at to find a stretch or a side, which a line or a flat curve can have
/// anywhere along it.
const FEWEST: f64 = 16.0;

/// The most points looked at on one curve.
const MOST: f64 = 16_384.0;

/// How far apart two curves have to be, on both sides of each other, to count as crossing: above
/// the rounding of coordinates, below any step a file rounds its numbers to.
const OFF: f64 = 1e-9;

/// The parameters looked at on `curve`, `at_least` stretches of it.
fn samples(curve: &Seg2, tol: f64, at_least: f64) -> impl Iterator<Item = f64> {
    let count = (curve.chords(tol).ceil() * POINTS).clamp(at_least, MOST) as u32;
    (0..=count).map(move |k| f64::from(k) / f64::from(count))
}

/// Each curve with its box, which says cheaply that a point is far from it.
fn boxed(others: &[Seg2]) -> Vec<(Aabb2, &Seg2)> {
    others.iter().map(|o| (o.bounds(), o)).collect()
}

/// How far `p` is from `bounds`: never more than from the curve in it.
fn off_box(p: Vec2, bounds: &Aabb2) -> f64 {
    let x = (bounds.min.x - p.x).max(p.x - bounds.max.x).max(0.0);
    let y = (bounds.min.y - p.y).max(p.y - bounds.max.y).max(0.0);
    crate::det::hypot(x, y)
}

fn near(p: Vec2, others: &[(Aabb2, &Seg2)], tol: f64) -> bool {
    others
        .iter()
        .any(|(b, o)| off_box(p, b) <= tol && o.distance_to(p) <= tol)
}

/// The point of `others` nearest to `p`.
fn nearest(p: Vec2, others: &[(Aabb2, &Seg2)]) -> Option<Vec2> {
    let mut best = None::<(f64, Vec2)>;
    for (b, o) in others {
        if best.is_some_and(|(d, _)| off_box(p, b) > d) {
            continue;
        }
        let q = o.point_at(o.closest_param(p));
        let d = q.dist(p);
        if best.is_none_or(|(least, _)| d < least) {
            best = Some((d, q));
        }
    }
    best.map(|(_, q)| q)
}

/// The pairs of `boxes`, by their places in the list, that meet and belong to different owners
/// (the number with each box), found by sweeping along the longer side of them all. `None` where
/// it takes more than `looks` pairs to look at or more than `most` meet.
#[must_use]
pub fn boxes_that_meet(
    boxes: &[(usize, Aabb2)],
    looks: usize,
    most: usize,
) -> Option<Vec<(usize, usize)>> {
    let all = boxes.iter().fold(Aabb2::EMPTY, |all, (_, b)| all.union(b));
    let across = all.max.x - all.min.x >= all.max.y - all.min.y;
    let along = |p: Vec2| if across { p.x } else { p.y };
    let mut order: Vec<(usize, usize, &Aabb2)> = boxes
        .iter()
        .enumerate()
        .map(|(i, (owner, b))| (i, *owner, b))
        .collect();
    order.sort_by(|a, b| along(a.2.min).total_cmp(&along(b.2.min)));
    let mut open: Vec<(usize, usize, &Aabb2)> = Vec::new();
    let mut looked = 0;
    let mut met = Vec::new();
    for (i, owner, b) in order {
        open.retain(|(_, _, o)| along(o.max) >= along(b.min));
        looked += open.len();
        if looked > looks {
            return None;
        }
        met.extend(
            open.iter()
                .filter(|(_, other, o)| *other != owner && o.meets(b))
                .map(|(j, _, _)| (i, *j)),
        );
        if met.len() > most {
            return None;
        }
        open.push((i, owner, b));
    }
    Some(met)
}

/// Whether every point of `curve` lies within `tol` of one of `others`, looked at in the middle
/// first, where a curve that only meets the others at its ends is off them. A curve no longer than
/// ten times `tol` runs along nothing: it is that near a curve it crosses as well.
#[must_use]
pub fn runs_along(curve: &Seg2, others: &[Seg2], tol: f64) -> bool {
    curve.length() > 10.0 * tol && stays_near(curve, others, tol)
}

/// [`runs_along`] of a curve of any length: a short one may only cross the others, so ask this of
/// a piece of an outline whose longer pieces run along them.
#[must_use]
pub fn stays_near(curve: &Seg2, others: &[Seg2], tol: f64) -> bool {
    let others = boxed(others);
    near(curve.mid(), &others, tol)
        && samples(curve, tol, POINTS).all(|t| near(curve.point_at(t), &others, tol))
}

/// Whether `a` and `b` lie within `tol` of each other over a stretch longer than ten times `tol`,
/// and not only where they meet or cross.
#[must_use]
pub fn share_a_stretch(a: &Seg2, b: &Seg2, tol: f64) -> bool {
    let along = |a: &Seg2, b: &Seg2| {
        let (mut run, mut last) = (0.0, None::<Vec2>);
        let b = [(b.bounds(), b)];
        samples(a, tol, FEWEST).any(|t| {
            let p = a.point_at(t);
            if !near(p, &b, tol) {
                (run, last) = (0.0, None);
                return false;
            }
            run += last.map_or(0.0, |q| q.dist(p));
            last = Some(p);
            run > 10.0 * tol
        })
    };
    along(a, b) || along(b, a)
}

/// On which sides of `curve`, seen along it, the nearest of `others` lies: (left, right).
#[must_use]
pub fn sides_beside(curve: &Seg2, others: &[Seg2], tol: f64) -> (bool, bool) {
    let others = boxed(others);
    let mut sides = (false, false);
    for t in samples(curve, tol, FEWEST) {
        if sides == (true, true) {
            break;
        }
        let p = curve.point_at(t);
        let along = curve.derivative(t);
        let Some(q) = nearest(p, &others).filter(|_| along.len() > 0.0) else {
            continue;
        };
        let left = along.cross(q - p) / along.len();
        sides = (sides.0 || left > OFF, sides.1 || left < -OFF);
    }
    sides
}

/// The most pieces [`stays_within`] halves a curve into before it stops and says the curve may
/// leave.
const MOST_PIECES: usize = 4096;

/// Whether every point of `curve`, between the points looked at too, lies within `tol` of `on`,
/// a line or an arc as drawn (past its ends the distance is to the nearer end). The curve lies in
/// the convex hull of its controls, so how far those get from `on` bounds how far the curve gets;
/// where that bound is over `tol` the curve is halved and each half bounded again, as long as no
/// point reached on it is over. `true` is certain. `false` is a point of the curve farther than
/// `tol`, an `on` that is neither a line nor an arc, or [`MOST_PIECES`] pieces that did not settle
/// it: a curve nearer than `tol` by less than the halving can show counts as leaving.
#[must_use]
pub fn stays_within(curve: &Seg2, on: &Seg2, tol: f64) -> bool {
    if !matches!(on, Seg2::Line { .. } | Seg2::Arc { .. }) {
        return false;
    }
    let near = |p: Vec2| on.distance_to(p) <= tol;
    if !(near(curve.start()) && near(curve.end())) {
        return false;
    }
    let mut open = vec![*curve];
    let mut halved = 0;
    while let Some(piece) = open.pop() {
        if hull_off(&piece, on).is_some_and(|d| d <= tol) {
            continue;
        }
        halved += 1;
        let (head, tail) = piece.split_half();
        if halved > MOST_PIECES || !near(head.end()) {
            return false;
        }
        open.push(tail);
        open.push(head);
    }
    true
}

/// At most how far a point of `piece` gets from `on`, a line or an arc as drawn, from points whose
/// convex hull holds the piece: a line's ends, a Bézier's or a conic's controls (its weight is
/// positive), an arc's ends and the corner where the tangents at its ends meet (an arc of at most
/// a quarter turn). `None` for a longer arc, a point that is not finite, or an `on` of another kind.
fn hull_off(piece: &Seg2, on: &Seg2) -> Option<f64> {
    let hull: Vec<Vec2> = match *piece {
        Seg2::Line { a, b } => vec![a, b],
        Seg2::Cubic { p0, p1, p2, p3 } => vec![p0, p1, p2, p3],
        Seg2::Conic { a, apex, b, w } if w > 0.0 => vec![a, apex, b],
        Seg2::Bezier { n, p } => crate::sketch::bezier_controls(n, &p).to_vec(),
        Seg2::Arc {
            center,
            radius,
            start,
            sweep,
        } if sweep.abs() <= std::f64::consts::FRAC_PI_2 => {
            let half = 0.5 * sweep;
            vec![
                center + Vec2::from_angle(start) * radius,
                center + Vec2::from_angle(start + half) * (radius / crate::det::cos(half)),
                center + Vec2::from_angle(start + sweep) * radius,
            ]
        }
        _ => return None,
    };
    if !hull.iter().all(|p| p.is_finite()) {
        return None;
    }
    let farthest = |f: &dyn Fn(Vec2) -> f64| hull.iter().map(|&p| f(p)).fold(0.0, f64::max);
    let off = match *on {
        // The distance to a segment is convex: largest at a corner of the hull.
        Seg2::Line { a, b } => farthest(&|p| crate::profile::segment_distance(p, p, a, b)),
        Seg2::Arc {
            center,
            radius,
            start,
            sweep,
        } => {
            // Outside the circle by at most the farthest corner, inside it by at most the radius
            // less how far the centre is from the hull.
            let circle =
                farthest(&|p| p.dist(center) - radius).max(radius - off_hull(center, &hull));
            let full = sweep.abs() >= std::f64::consts::TAU - 1e-12;
            if full
                || (sweep.abs() <= std::f64::consts::PI
                    && hull.iter().all(|&p| in_wedge(p - center, start, sweep)))
            {
                circle
            } else {
                // Part of the hull lies past an end of the arc: no farther from the arc than from
                // either end, or than the piece's start plus how far the hull reaches from it.
                let [e0, e1] =
                    [start, start + sweep].map(|a| center + Vec2::from_angle(a) * radius);
                let first = piece.start();
                let lipschitz = on.distance_to(first) + farthest(&|p| p.dist(first));
                farthest(&|p| p.dist(e0))
                    .min(farthest(&|p| p.dist(e1)))
                    .min(lipschitz)
            }
        }
        _ => return None,
    };
    off.is_finite().then_some(off)
}

/// Whether the direction `v` from an arc's centre lies between its start angle and its end, the
/// arc sweeping at most half a turn (the centre itself counts).
fn in_wedge(v: Vec2, start: f64, sweep: f64) -> bool {
    let (d0, d1) = (Vec2::from_angle(start), Vec2::from_angle(start + sweep));
    if sweep >= 0.0 {
        d0.cross(v) >= 0.0 && v.cross(d1) >= 0.0
    } else {
        d1.cross(v) >= 0.0 && v.cross(d0) >= 0.0
    }
}

/// How far `c` is from the convex hull of `hull`: 0 inside a triangle of its points (or on the
/// line of three in a row, which only makes the bound it feeds larger), else the distance to the
/// nearest segment between two of them.
fn off_hull(c: Vec2, hull: &[Vec2]) -> f64 {
    let mut off = f64::INFINITY;
    for (i, &a) in hull.iter().enumerate() {
        for (j, &b) in hull.iter().enumerate().skip(i) {
            off = off.min(crate::profile::segment_distance(c, c, a, b));
            for &d in hull.iter().skip(j + 1).filter(|_| j > i) {
                let s = [(a, b), (b, d), (d, a)].map(|(p, q)| (q - p).cross(c - p));
                if s.iter().all(|&x| x >= 0.0) || s.iter().all(|&x| x <= 0.0) {
                    return 0.0;
                }
            }
        }
    }
    off
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(ax: f64, ay: f64, bx: f64, by: f64) -> Seg2 {
        Seg2::Line {
            a: Vec2::new(ax, ay),
            b: Vec2::new(bx, by),
        }
    }

    #[test]
    fn a_curve_runs_along_the_two_parts_it_was_split_into_and_not_along_one() {
        let whole = Seg2::Cubic {
            p0: Vec2::new(0.0, 0.0),
            p1: Vec2::new(1.0, 4.0),
            p2: Vec2::new(6.0, 5.0),
            p3: Vec2::new(9.0, 0.0),
        };
        let (a, b) = whole.split_at(0.37);
        assert!(runs_along(&whole, &[a, b], 1e-3));
        assert!(runs_along(&a, &[whole], 1e-3));
        assert!(!runs_along(&whole, &[a], 1e-3));
        assert!(!runs_along(&whole, &[b], 1e-3));
    }

    /// The whole tolerance is there for the gap, however far apart the points looked at are.
    #[test]
    fn a_curve_moved_by_nearly_the_tolerance_still_runs_along() {
        let curve = |dy: f64| Seg2::Cubic {
            p0: Vec2::new(0.0, dy),
            p1: Vec2::new(10.0, 40.0 + dy),
            p2: Vec2::new(60.0, 50.0 + dy),
            p3: Vec2::new(90.0, dy),
        };
        assert!(runs_along(&curve(0.0049), &[curve(0.0)], 0.005));
        assert!(!runs_along(&curve(0.02), &[curve(0.0)], 0.005));
    }

    #[test]
    fn a_line_that_crosses_is_on_both_sides_and_one_beside_on_one() {
        let side = line(0.0, 0.0, 10.0, 0.0);
        let sides = |l: Seg2| sides_beside(&l, &[side], 0.005);
        assert_eq!(sides(line(0.0, 0.004, 10.0, 0.004)), (false, true));
        assert_eq!(sides(line(10.0, 0.004, 0.0, 0.004)), (true, false));
        assert_eq!(sides(line(0.0, 0.002, 10.0, -0.001)), (true, true));
        assert_eq!(sides(side), (false, false));
    }

    #[test]
    fn a_stretch_is_shared_beside_and_not_at_a_corner_or_a_crossing() {
        let side = line(0.0, 0.0, 10.0, 0.0);
        let shared = |l: Seg2| share_a_stretch(&side, &l, 0.005);
        assert!(shared(line(4.0, 0.004, 5.0, 0.004)));
        assert!(shared(line(9.0, 0.001, 19.0, 0.001)));
        assert!(!shared(line(10.0, 0.0, 20.0, 0.0)));
        assert!(!shared(line(10.0, 0.0, 10.0, 5.0)));
        assert!(!shared(line(5.0, -1.0, 6.0, 1.0)));
    }

    #[test]
    fn a_line_beside_crossing_or_shorter_than_the_other_is_told_apart() {
        let side = line(0.0, 0.0, 10.0, 0.0);
        assert!(runs_along(&line(9.0, 0.001, 1.0, -0.001), &[side], 0.002));
        assert!(!runs_along(&line(0.0, 0.003, 10.0, 0.003), &[side], 0.002));
        assert!(!runs_along(&line(5.0, -1.0, 5.0, 1.0), &[side], 0.002));
        assert!(!runs_along(&line(0.0, 0.0, 11.0, 0.0), &[side], 0.002));
        assert!(!runs_along(&line(5.0, -0.001, 5.0, 0.001), &[side], 0.002));
    }

    #[test]
    fn boxes_of_different_owners_that_meet_are_paired_within_the_budgets() {
        let bounds = |x: f64, y: f64| Aabb2 {
            min: Vec2::new(x, y),
            max: Vec2::new(x + 1.0, y + 1.0),
        };
        let boxes = [
            (0, bounds(0.0, 0.0)),
            (0, bounds(0.5, 0.0)),
            (1, bounds(1.2, 0.5)),
            (2, bounds(1.2, 5.0)),
            (3, bounds(9.0, 0.0)),
        ];
        let sorted = |looks, most| {
            boxes_that_meet(&boxes, looks, most).map(|found| {
                let mut found: Vec<(usize, usize)> = found
                    .into_iter()
                    .map(|(a, b)| (a.min(b), a.max(b)))
                    .collect();
                found.sort_unstable();
                found
            })
        };
        assert_eq!(sorted(100, 100), Some(vec![(1, 2)]));
        assert_eq!(sorted(1, 100), None);
        assert_eq!(sorted(100, 0), None);
    }

    /// The cubic from (0, 0) to (1, 0) whose height is `k t (1 - t) (0.7 + 0.6 t)`, at most
    /// 1.0068e-5 from the line between them, at t = 0.5705 (#43676 review).
    fn bulge(k: f64) -> Seg2 {
        Seg2::Cubic {
            p0: Vec2::new(0.0, 0.0),
            p1: Vec2::new(1.0 / 3.0, k * 0.7 / 3.0),
            p2: Vec2::new(2.0 / 3.0, k * 1.3 / 3.0),
            p3: Vec2::new(1.0, 0.0),
        }
    }

    #[test]
    fn a_curve_leaving_a_line_between_the_points_looked_at_does_not_stay_within_it() {
        let (curve, on) = (bulge(3.942070221e-5), line(0.0, 0.0, 1.0, 0.0));
        let height = |t: f64| 3.942070221e-5 * t * (1.0 - t) * (0.7 + 0.6 * t);
        assert!((curve.point_at(0.3).y - height(0.3)).abs() < 1e-18);
        // Each eighth of the way is within 1e-5, the bulge between them is not.
        assert!((1..8).all(|s| on.distance_to(curve.point_at(f64::from(s) / 8.0)) <= 9.933e-6));
        assert!(on.distance_to(curve.point_at(0.5705)) > 1.0067e-5);
        assert!(!stays_within(&curve, &on, 1e-5));
        assert!(stays_within(&curve, &on, 1.007e-5));
    }

    #[test]
    fn a_curve_a_hair_off_a_line_or_an_arc_stays_within_it() {
        assert!(stays_within(&bulge(1e-5), &line(0.0, 0.0, 1.0, 0.0), 1e-5));
        // Past the line's end the distance is to the end.
        assert!(!stays_within(&bulge(1e-6), &line(0.0, 0.0, 0.5, 0.0), 1e-5));
        let arc = |radius: f64, sweep: f64| Seg2::Arc {
            center: Vec2::new(0.0, 0.0),
            radius,
            start: 0.3,
            sweep,
        };
        // A piece of a circle against that circle, a hair larger, or the arc stopping short of it.
        assert!(stays_within(&arc(4.0, 2.5), &arc(4.0 + 5e-6, 2.5), 1e-5));
        assert!(stays_within(
            &arc(4.0, -1.0).reversed(),
            &Seg2::Arc {
                center: Vec2::new(0.0, 0.0),
                radius: 4.0 - 5e-6,
                start: -0.7,
                sweep: 1.0
            },
            1e-5
        ));
        assert!(!stays_within(&arc(4.0, 2.5), &arc(4.0 + 2e-5, 2.5), 1e-5));
        assert!(!stays_within(&arc(4.0, 2.5), &arc(4.0, 2.4), 1e-5));
        // A whole circle has no ends.
        assert!(stays_within(
            &arc(4.0, 1.0),
            &arc(4.0, std::f64::consts::TAU),
            1e-5
        ));
    }

    #[test]
    fn a_curve_that_is_not_finite_or_a_curve_to_stay_near_of_another_kind_never_stays_within() {
        let on = line(0.0, 0.0, 1.0, 0.0);
        assert!(!stays_within(&bulge(f64::NAN), &on, 1e-5));
        assert!(!stays_within(&bulge(1e-6), &on, f64::NAN));
        assert!(!stays_within(&on, &bulge(0.0), 1e-5));
    }
}
