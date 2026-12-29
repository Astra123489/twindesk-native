// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// Pointer handoff maths: detect when the local cursor is pushed against the left/right
// screen edge and compute the entry point on the other computer's screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edge {
    Left,
    Right,
}

/// Some(edge) when the normalised cursor position (x, y in 0..1) is within `margin`
/// (fraction of the screen width) of the left or right edge.
pub fn edge_hit(x: f32, y: f32, margin: f32) -> Option<Edge> {
    if !(0.0..=1.0).contains(&x) || !(0.0..=1.0).contains(&y) || margin <= 0.0 {
        return None;
    }
    if x <= margin {
        Some(Edge::Left)
    } else if x >= 1.0 - margin {
        Some(Edge::Right)
    } else {
        None
    }
}

/// Entry point on the other computer: the opposite side, `inset` inside so it does not
/// immediately trigger a handoff back. The vertical position is preserved.
pub fn handoff_entry(edge: Edge, y: f32, inset: f32) -> (f32, f32) {
    let inset = inset.clamp(0.0, 0.5);
    let ey = y.clamp(0.0, 1.0);
    let ex = match edge {
        Edge::Right => inset,
        Edge::Left => 1.0 - inset,
    };
    (ex, ey)
}

/// Parse a drag end point "x2,y2" (each 0..1).
pub fn parse_drag_end(value: &str) -> Option<(f32, f32)> {
    let (a, b) = value.trim().split_once(',')?;
    let x = a.trim().parse::<f32>().ok()?;
    let y = b.trim().parse::<f32>().ok()?;
    if !(0.0..=1.0).contains(&x) || !(0.0..=1.0).contains(&y) {
        return None;
    }
    Some((x, y))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edge_hit_detects_left_and_right_margins() {
        assert_eq!(edge_hit(0.001, 0.5, 0.003), Some(Edge::Left));
        assert_eq!(edge_hit(0.0, 0.0, 0.003), Some(Edge::Left));
        assert_eq!(edge_hit(0.999, 0.5, 0.003), Some(Edge::Right));
        assert_eq!(edge_hit(1.0, 1.0, 0.003), Some(Edge::Right));
        assert_eq!(edge_hit(0.5, 0.5, 0.003), None);
        assert_eq!(edge_hit(0.01, 0.5, 0.003), None);
        assert_eq!(edge_hit(0.5, 0.5, 0.0), None);
        assert_eq!(edge_hit(-0.1, 0.5, 0.003), None);
        assert_eq!(edge_hit(0.5, 1.2, 0.003), None);
    }

    #[test]
    fn parses_drag_end_points() {
        assert_eq!(parse_drag_end("0.7,0.4"), Some((0.7, 0.4)));
        assert_eq!(parse_drag_end(" 0,1 "), Some((0.0, 1.0)));
        assert_eq!(parse_drag_end("1.2,0.5"), None);
        assert_eq!(parse_drag_end("-0.1,0.5"), None);
        assert_eq!(parse_drag_end("0.5"), None);
        assert_eq!(parse_drag_end("a,b"), None);
        assert_eq!(parse_drag_end(""), None);
    }

    #[test]
    fn handoff_entry_crosses_to_the_opposite_side() {
        // Pushing off the right edge enters at the left side of the peer, and vice versa.
        assert_eq!(handoff_entry(Edge::Right, 0.4, 0.05), (0.05, 0.4));
        assert_eq!(handoff_entry(Edge::Left, 0.9, 0.05), (0.95, 0.9));
        // Y is clamped; inset is clamped to half the screen.
        assert_eq!(handoff_entry(Edge::Right, 2.0, 0.05), (0.05, 1.0));
        assert_eq!(handoff_entry(Edge::Left, -1.0, 0.9), (0.5, 0.0));
        // The entry point must not itself count as an edge hit for the normal margin.
        let (ex, ey) = handoff_entry(Edge::Right, 0.5, 0.05);
        assert_eq!(edge_hit(ex, ey, 0.003), None);
    }
}
