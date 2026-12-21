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

const MAX_VOLTAGE_HISTORY: usize = 10;

pub struct Battery {
    nominal_voltage_mv: u32,
    capacity_ah: u32,
    voltage_tolerance_mv: u32,
    voltage_history: [u32; MAX_VOLTAGE_HISTORY],
    history_len: usize,
}

impl Battery {
    pub fn new(nominal_voltage_mv: u32, voltage_mv: u32, capacity_ah: u32) -> Self {
        Self::new_with_tolerance(nominal_voltage_mv, voltage_mv, capacity_ah, 0)
    }

    pub fn new_with_tolerance(
        nominal_voltage_mv: u32,
        voltage_mv: u32,
        capacity_ah: u32,
        voltage_tolerance_mv: u32,
    ) -> Self {
        let mut voltage_history = [0; MAX_VOLTAGE_HISTORY];

        voltage_history[0] = voltage_mv;
        Self {
            nominal_voltage_mv,
            capacity_ah,
            voltage_tolerance_mv,
            voltage_history,
            history_len: 1,
        }
    }

    pub fn is_low_voltage(&self, threshold_mv: u32) -> bool {
        crate::is_low_voltage(self.voltage_mv(), threshold_mv)
    }

    pub fn voltage_mv(&self) -> u32 {
        self.voltage_history[self.history_len - 1]
    }

    pub fn update_voltage(&mut self, voltage_mv: u32) {
        if self.history_len < MAX_VOLTAGE_HISTORY {
            self.voltage_history[self.history_len] = voltage_mv;
            self.history_len += 1;
        } else {
            self.voltage_history.copy_within(1.., 0);
            self.voltage_history[MAX_VOLTAGE_HISTORY - 1] = voltage_mv;
        }
    }

    pub fn voltage_history(&self) -> &[u32] {
        &self.voltage_history[..self.history_len]
    }

    pub fn previous_voltage_mv(&self) -> Option<u32> {
        if self.history_len < 2 {
            None
        } else {
            Some(self.voltage_history[self.history_len - 2])
        }
    }

    pub fn nominal_voltage_mv(&self) -> u32 {
        self.nominal_voltage_mv
    }

    pub fn capacity_ah(&self) -> u32 {
        self.capacity_ah
    }

    pub fn voltage_trend(&self) -> VoltageTrend {
        let history = self.voltage_history();

        match history {
            [] | [_] => VoltageTrend::Unknown, //Cronologia vuota o con un solo elemento -> Unknow Voltage Trend

            [first, .., last] => {
                let difference = last.abs_diff(*first);

                if difference <= self.voltage_tolerance_mv {
                    VoltageTrend::Stable
                } else if last > first {
                    VoltageTrend::Rising
                } else {
                    VoltageTrend::Falling
                }
            }
        }
    }
    pub fn voltage_stability(&self) -> VoltageStability {
        let mut previous_direction: Option<VoltageTrend> = None;

        for pair in self.voltage_history().windows(2) {
            let previous = pair[0];
            let current = pair[1];

            let difference = current.abs_diff(previous);

            if difference <= self.voltage_tolerance_mv {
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
