#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VoltageTrend {
    Unknown,
    Rising,
    Falling,
    Stable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VoltageStability {
    Stable,
    Oscillating,
}

pub struct VoltageAnalyzer {
    tolerance_mv: u32,
}

impl VoltageAnalyzer {
    pub fn new(tolerance_mv: u32) -> Self {
        Self { tolerance_mv }
    }

    pub fn trend(&self, history: &[u32]) -> VoltageTrend {
        match history {
            [] | [_] => VoltageTrend::Unknown,

            [first, .., last] => {
                let difference = last.abs_diff(*first);

                if difference <= self.tolerance_mv {
                    VoltageTrend::Stable
                } else if last > first {
                    VoltageTrend::Rising
                } else {
                    VoltageTrend::Falling
                }
            }
        }
    }

    pub fn stability(&self, history: &[u32]) -> VoltageStability {
        let mut previous_direction: Option<VoltageTrend> = None;

        for pair in history.windows(2) {
            let previous = pair[0];
            let current = pair[1];

            let difference = current.abs_diff(previous);

            if difference <= self.tolerance_mv {
                continue;
            }

            let direction = if current > previous {
                VoltageTrend::Rising
            } else {
                VoltageTrend::Falling
            };

            match previous_direction {
                Some(previous) if previous != direction => {
                    return VoltageStability::Oscillating;
                }
                _ => previous_direction = Some(direction),
            }
        }

        VoltageStability::Stable
    }
}