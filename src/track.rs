use bevy::prelude::*;

pub const EDGE: f32 = 8.;
pub const LANES: [f32; 4] = [-5.25, -1.75, 1.75, 5.25];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Surface {
    Tarmac,
    Gravel,
    Ice,
}

impl Surface {
    pub fn grip(self) -> f32 {
        match self {
            Self::Tarmac => 10.,
            Self::Gravel => 5.,
            Self::Ice => 2.4,
        }
    }
}

#[derive(Clone, Copy)]
pub struct Sample {
    pub pos: Vec2,
    pub dir: Vec2,
    pub distance: f32,
}

impl Sample {
    pub fn lane(self, offset: f32) -> Vec2 {
        self.pos + self.dir.perp() * offset
    }
}

pub struct Track {
    pub points: Vec<Sample>,
    pub length: f32,
}

impl Track {
    pub fn breakwater() -> Self {
        // Closed Catmull-Rom, sampled once. Distances are in metres, not spline time.
        let knots = [
            (0., 0.),
            (0., -37.),
            (24., -67.),
            (78., -66.),
            (109., -85.),
            (144., -69.),
            (138., -28.),
            (97., -4.),
            (100., 35.),
            (75., 58.),
            (27., 55.),
            (0., 35.),
        ]
        .map(|(x, y)| Vec2::new(x, y));
        let n = knots.len();
        let mut points = Vec::new();
        let mut distance = 0.;
        let mut last = knots[0];
        for i in 0..n {
            let [a, b, c, d] = [n - 1, 0, 1, 2].map(|j| knots[(i + j) % n]);
            for k in 0..24 {
                let t = k as f32 / 24.;
                let u = c - a;
                let v = 2. * a - 5. * b + 4. * c - d;
                let w = 3. * (b - c) + d - a;
                let pos = b + 0.5 * t * (u + t * (v + t * w));
                let dir = (u + t * (2. * v + 3. * t * w)).normalize();
                distance += pos.distance(last);
                points.push(Sample { pos, dir, distance });
                last = pos;
            }
        }
        let length = distance + last.distance(knots[0]);
        Self { points, length }
    }

    pub fn at(&self, distance: f32) -> Sample {
        let s = distance.rem_euclid(self.length);
        let i = self
            .points
            .partition_point(|p| p.distance <= s)
            .saturating_sub(1);
        let a = self.points[i];
        let b = self.points[(i + 1) % self.points.len()];
        let t = (s - a.distance) / a.pos.distance(b.pos);
        Sample {
            pos: a.pos.lerp(b.pos, t),
            dir: a.dir.lerp(b.dir, t).normalize(),
            distance,
        }
    }

    pub fn project(&self, pos: Vec2, previous: f32) -> (f32, f32) {
        let mut nearest = f32::INFINITY;
        let mut along = 0.;
        for (i, a) in self.points.iter().enumerate() {
            let edge = self.points[(i + 1) % self.points.len()].pos - a.pos;
            let t = ((pos - a.pos).dot(edge) / edge.length_squared()).clamp(0., 1.);
            let d = pos.distance_squared(a.pos + edge * t);
            if d < nearest {
                nearest = d;
                along = a.distance + edge.length() * t;
            }
        }
        let lap = ((previous - along) / self.length).round();
        (along + lap * self.length, nearest.sqrt())
    }

    pub fn surface(&self, distance: f32) -> Surface {
        match distance.rem_euclid(self.length) / self.length {
            0.23..0.45 => Surface::Gravel,
            0.61..0.79 => Surface::Ice,
            _ => Surface::Tarmac,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn progress_survives_lap_seam_in_both_directions() {
        let track = Track::breakwater();
        for (previous, expected) in [(track.length - 1., track.length + 1.), (1., -1.)] {
            let (s, d) = track.project(track.at(expected).pos, previous);
            assert!((s - expected).abs() < 0.001 && d < 0.001);
        }
    }
}
