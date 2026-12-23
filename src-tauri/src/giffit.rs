//! Finding the GIF just under a size goal. A GIF has no bitrate to set, so the picture is scaled
//! (`ExportOptions::gif_scale`), and each result says where to look next.

/// Encodes made for one size goal before giving up.
pub const MAX_TRIES: usize = 8;
/// A result this close under the goal is kept.
const CLOSE: f64 = 0.92;

/// The next scale to try after `tries` of (scale, bytes), between `floor` and 1; `step` is the
/// smallest change that makes another picture. `None`: the best result so far is the one.
pub fn next_scale(tries: &[(f64, u64)], target: u64, floor: f64, step: f64) -> Option<f64> {
    let t = target as f64;
    let under = tries.iter().filter(|x| x.1 <= target).max_by(|a, b| a.0.total_cmp(&b.0));
    let over = tries.iter().filter(|x| x.1 > target).min_by(|a, b| a.0.total_cmp(&b.0));
    if under.is_some_and(|u| u.1 as f64 >= t * CLOSE || u.0 > 1.0 - step) {
        return None;
    }
    // Size goes with a power of the scale; the two tries nearest the goal say which.
    let mut near: Vec<(f64, f64)> = tries.iter().map(|x| (x.0, x.1.max(1) as f64)).collect();
    near.sort_by(|a, b| (a.1 / t).ln().abs().total_cmp(&(b.1 / t).ln().abs()));
    let &(q, size) = near.first()?;
    let power = near.iter().find(|x| (x.0 - q).abs() >= step).map_or(2.0, |x| ((size / x.1).ln() / (q / x.0).ln()).clamp(1.0, 3.0));
    let power = if power.is_finite() { power } else { 2.0 };
    let mut next = q * (t * 0.96 / size).powf(1.0 / power);
    let low = under.map_or(floor, |u| u.0 + step);
    let high = over.map_or(1.0, |o| o.0 - step);
    if low > high {
        return None;
    }
    next = next.clamp(low, high);
    (!tries.iter().any(|x| (x.0 - next).abs() < step / 2.0)).then_some(next)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Runs the search against a made-up encoder; the best result under the goal and the tries.
    fn run(size_at: impl Fn(f64) -> u64, target: u64) -> (Option<u64>, usize) {
        let (mut tries, mut q) = (Vec::new(), 1.0);
        loop {
            tries.push((q, size_at(q)));
            match next_scale(&tries, target, 0.13, 0.006) {
                Some(n) if tries.len() < MAX_TRIES => q = n,
                _ => break,
            }
        }
        (tries.iter().map(|x| x.1).filter(|s| *s <= target).max(), tries.len())
    }

    #[test]
    fn lands_close_under_the_goal_and_never_counts_one_over() {
        for power in [1.2, 1.7, 2.0, 2.6] {
            for full in [3.0e6, 6.0e6, 20.0e6] {
                let (got, n) = run(|q: f64| (full * q.powf(power)) as u64, 2_000_000);
                let got = got.expect("something fits");
                assert!((1_840_000..=2_000_000).contains(&got), "power {power} full {full}: {got}");
                assert!(n <= 5, "{n} tries");
            }
        }
    }

    #[test]
    fn a_step_in_the_sizes_still_ends_under() {
        // Fewer frames below 0.6: the size jumps there.
        let (got, _) = run(|q: f64| (8.0e6 * q * q * if q < 0.6 { 0.75 } else { 1.0 }) as u64, 2_500_000);
        assert!(got.is_some_and(|s| s > 2_000_000 && s <= 2_500_000), "{got:?}");
    }

    #[test]
    fn stops_when_it_fits_at_full_size_or_cannot() {
        assert_eq!(next_scale(&[(1.0, 100)], 2_000_000, 0.1, 0.006), None);
        assert_eq!(next_scale(&[(0.13, 3_000_000)], 2_000_000, 0.13, 0.006), None);
        assert_eq!(run(|_| 5_000_000, 2_000_000).0, None);
    }
}
