//! CSS `cubic-bezier()` timing.

/// The value of the curve through `[x1, y1, x2, y2]` when `progress` of the time
/// has passed.
pub fn ease([x1, y1, x2, y2]: [f64; 4], progress: f64) -> f64 {
    if progress <= 0.0 {
        return 0.0;
    }
    if progress >= 1.0 {
        return 1.0;
    }
    let curve = |a: f64, b: f64, t: f64| {
        let s = 1.0 - t;
        3.0 * s * s * t * a + 3.0 * s * t * t * b + t * t * t
    };
    // x only grows with t, so halving finds the t of a given x.
    let (mut low, mut high) = (0.0, 1.0);
    for _ in 0..24 {
        let middle = (low + high) / 2.0;
        if curve(x1, x2, middle) < progress {
            low = middle;
        } else {
            high = middle;
        }
    }
    curve(y1, y2, (low + high) / 2.0)
}

#[cfg(test)]
mod tests {
    use super::ease;

    #[test]
    fn a_curve_starts_and_ends_with_its_time() {
        let css_ease = [0.25, 0.1, 0.25, 1.0];
        assert_eq!(ease(css_ease, 0.0), 0.0);
        assert_eq!(ease(css_ease, 1.0), 1.0);
        assert!((ease(css_ease, 0.5) - 0.8024).abs() < 1e-3);
        assert!((ease([0.0, 0.0, 1.0, 1.0], 0.3) - 0.3).abs() < 1e-5);
    }
}
