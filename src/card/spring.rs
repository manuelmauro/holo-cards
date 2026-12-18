//! A damped spring, used for every animated value so motion feels physical,
//! like the springs in the CSS original.

use std::ops::{Add, Mul, Sub};

#[derive(Clone, Copy, Debug)]
pub struct Spring<T> {
    pub value: T,
    pub velocity: T,
}

impl<T> Spring<T>
where
    T: Copy + Add<Output = T> + Sub<Output = T> + Mul<f32, Output = T>,
{
    /// A spring at rest at `value`; `zero` is `T`'s zero, for the velocity.
    pub fn new(value: T, zero: T) -> Self {
        Self {
            value,
            velocity: zero,
        }
    }

    /// Advances the spring by `dt` seconds toward `target`.
    pub fn step(&mut self, target: T, stiffness: f32, damping: f32, dt: f32) {
        let accel = (target - self.value) * stiffness - self.velocity * damping;
        self.velocity = self.velocity + accel * dt;
        self.value = self.value + self.velocity * dt;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settles_on_the_target() {
        let mut spring = Spring::new(0.0, 0.0);
        for _ in 0..600 {
            spring.step(1.0, 70.0, 14.0, 1.0 / 60.0);
        }
        assert!((spring.value - 1.0).abs() < 1e-4);
        assert!(spring.velocity.abs() < 1e-3);
    }

    #[test]
    fn underdamped_spring_overshoots() {
        let mut spring = Spring::new(0.0, 0.0);
        let mut peak: f32 = 0.0;
        for _ in 0..120 {
            spring.step(1.0, 45.0, 4.0, 1.0 / 60.0);
            peak = peak.max(spring.value);
        }
        assert!(peak > 1.0);
    }
}
