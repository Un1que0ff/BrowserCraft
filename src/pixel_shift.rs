// Pixel shift (Settings -> Look -> Pixel shift): against burn-in on OLED screens.
//
// Text and icons that never move (tab titles, the address bar, the buttons) light
// the same pixels for hours, and on an OLED screen those pixels wear faster than
// the rest: after a long time they can stay faintly visible ("burn-in"). Moving
// them a pixel at a time spreads that wear over the pixels around them. It is the
// same idea as an OLED monitor's or TV's "pixel shift" / "screen shift" (LG,
// Samsung, MSI), and the Pixel 2's always-on screen, which moves its clock by at
// most one pixel each minute so the move is never seen.
//
// So: one step = one pixel, never a jump, and the steps go over every place in a
// square of +-`distance` pixels (a snake line, then back the same way), so each
// place gets about the same time. Works with any theme (not only OLED).
// Shared by the Windows and Linux versions; no platform code here.

/// How far it may move (min, default, max) in px.
pub const DISTANCE: (i32, i32, i32) = (1, 2, 4);
/// Seconds between steps that can be chosen; 60 is the default.
pub const INTERVALS: [u32; 6] = [30, 60, 120, 300, 900, 3600];
pub const DEFAULT_INTERVAL: u32 = 60;

/// A chosen interval, or the nearest allowed one.
pub fn valid_interval(secs: u32) -> u32 {
    *INTERVALS.iter().min_by_key(|&&i| (i as i64 - secs as i64).abs()).unwrap_or(&DEFAULT_INTERVAL)
}

pub fn valid_distance(px: i32) -> i32 {
    px.clamp(DISTANCE.0, DISTANCE.2)
}

/// Every place of the square in snake order: row by row from the top, every
/// other row backwards, so neighbours in the list are one pixel apart.
fn path(distance: i32) -> Vec<(i32, i32)> {
    let d = valid_distance(distance);
    let mut out = Vec::with_capacity(((2 * d + 1) * (2 * d + 1)) as usize);
    for (row, y) in (-d..=d).enumerate() {
        if row % 2 == 0 {
            out.extend((-d..=d).map(|x| (x, y)));
        } else {
            out.extend((-d..=d).rev().map(|x| (x, y)));
        }
    }
    out
}

/// Offset (x, y) in px for step number `step`. The path is walked forwards and
/// then backwards (no jump from its end to its start), starting in the middle
/// of the square so step 0 is near the normal place.
pub fn offset(step: u64, distance: i32) -> (i32, i32) {
    let p = path(distance);
    let n = p.len() as u64;
    let cycle = 2 * n - 2;
    // Start at the middle place (the centre of the square).
    let i = (step + n / 2) % cycle;
    let i = if i < n { i } else { cycle - i };
    p[i as usize]
}

/// Step number for "now": steps since the Unix epoch, so the place goes on where
/// it was after a restart instead of starting in the middle again.
pub fn step_now(interval: u32) -> u64 {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    secs / interval.max(1) as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps_are_one_pixel() {
        for d in DISTANCE.0..=DISTANCE.2 {
            let n = ((2 * d + 1) * (2 * d + 1)) as u64;
            let mut last = offset(0, d);
            for step in 1..(4 * n + 7) {
                let o = offset(step, d);
                let moved = (o.0 - last.0).abs() + (o.1 - last.1).abs();
                assert_eq!(moved, 1, "distance {d}, step {step}: {last:?} -> {o:?}");
                assert!(o.0.abs() <= d && o.1.abs() <= d);
                last = o;
            }
        }
    }

    #[test]
    fn every_place_is_visited() {
        for d in DISTANCE.0..=DISTANCE.2 {
            let n = ((2 * d + 1) * (2 * d + 1)) as usize;
            let mut seen = std::collections::HashSet::new();
            for step in 0..(2 * n as u64) {
                seen.insert(offset(step, d));
            }
            assert_eq!(seen.len(), n, "distance {d}");
        }
    }

    #[test]
    fn starts_in_the_middle() {
        assert_eq!(offset(0, 2), (0, 0));
        assert_eq!(offset(0, 1), (0, 0));
    }

    #[test]
    fn limits() {
        assert_eq!(valid_distance(0), 1);
        assert_eq!(valid_distance(9), 4);
        assert_eq!(valid_interval(0), 30);
        assert_eq!(valid_interval(61), 60);
        assert_eq!(valid_interval(100_000), 3600);
        // Out-of-range distance still gives offsets inside the allowed square.
        let o = offset(12345, 99);
        assert!(o.0.abs() <= 4 && o.1.abs() <= 4);
    }
}
