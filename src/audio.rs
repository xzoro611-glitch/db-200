//! Audio plugins work on PCM frames. Voice chain:
//! mic -> input plugins -> Opus -> DAVE -> network -> DAVE -> Opus -> output plugins -> speaker

pub trait AudioPlugin {
    fn name(&self) -> &'static str;
    fn process(&self, pcm: &mut [f32]);
}

/// 0-300% gain with a soft limiter, so loud audio does not hard-clip.
pub struct VolumeBoost {
    pub percent: u32,
}

impl AudioPlugin for VolumeBoost {
    fn name(&self) -> &'static str {
        "Volume Boost"
    }
    fn process(&self, pcm: &mut [f32]) {
        let gain = self.percent.min(300) as f32 / 100.0;
        for s in pcm {
            *s = soft_limit(*s * gain);
        }
    }
}

fn soft_limit(x: f32) -> f32 {
    const KNEE: f32 = 0.8;
    let a = x.abs();
    if a <= KNEE {
        return x;
    }
    let room = 1.0 - KNEE;
    x.signum() * (KNEE + room * ((a - KNEE) / room).tanh())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn boosts_without_clipping() {
        let mut pcm = [0.1, 0.9, -0.9];
        VolumeBoost { percent: 300 }.process(&mut pcm);
        assert!((pcm[0] - 0.3).abs() < 1e-6);
        assert!(pcm.iter().all(|s| s.abs() <= 1.0));
    }
}
