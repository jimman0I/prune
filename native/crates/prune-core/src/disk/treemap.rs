//! Laying blocks out so that each one's area is its share and none is a sliver:
//! the squarified treemap (Bruls, Huizing and van Wijk).

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl Rect {
    pub fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.x && x < self.x + self.width && y >= self.y && y < self.y + self.height
    }
}

/// One rectangle for each size, in the same order. Sizes come largest first.
pub fn layout(sizes: &[u64], width: f32, height: f32) -> Vec<Rect> {
    let total: f64 = sizes.iter().map(|s| *s as f64).sum();
    let mut out = vec![Rect::default(); sizes.len()];
    if total <= 0.0 || width <= 0.0 || height <= 0.0 {
        return out;
    }
    let scale = f64::from(width) * f64::from(height) / total;
    let area = |i: usize| sizes[i] as f64 * scale;
    // What is left to fill.
    let (mut x, mut y, mut w, mut h) = (0.0, 0.0, f64::from(width), f64::from(height));
    let mut from = 0;
    while from < sizes.len() {
        let side = w.min(h);
        let mut to = from + 1;
        let mut sum = area(from);
        let mut worst = shape(area(from), area(from), sum, side);
        while to < sizes.len() {
            let next = shape(area(from), area(to), sum + area(to), side);
            if next > worst {
                break;
            }
            worst = next;
            sum += area(to);
            to += 1;
        }
        // The last row takes what is left, so rounding leaves no gap.
        let thick = if to == sizes.len() { w.max(h) } else { (sum / side).min(w.max(h)) };
        let across = w >= h;
        let mut along = 0.0;
        for (i, rect) in out.iter_mut().enumerate().take(to).skip(from) {
            let long = if sum > 0.0 { area(i) / sum * side } else { 0.0 };
            *rect = if across {
                Rect { x: x as f32, y: (y + along) as f32, width: thick as f32, height: long as f32 }
            } else {
                Rect { x: (x + along) as f32, y: y as f32, width: long as f32, height: thick as f32 }
            };
            along += long;
        }
        if across {
            x += thick;
            w = (w - thick).max(0.0);
        } else {
            y += thick;
            h = (h - thick).max(0.0);
        }
        from = to;
    }
    out
}

/// How far from square the worst block of a row is; 1 is square.
fn shape(largest: f64, smallest: f64, sum: f64, side: f64) -> f64 {
    if smallest <= 0.0 || sum <= 0.0 || side <= 0.0 {
        return f64::INFINITY;
    }
    let (sum, side) = (sum * sum, side * side);
    (side * largest / sum).max(sum / (side * smallest))
}
