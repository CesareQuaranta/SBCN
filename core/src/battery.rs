use crate::voltage_analyzer::VoltageAnalyzer;

pub use crate::voltage_analyzer::{
    VoltageStability,
    VoltageTrend,
};

const MAX_VOLTAGE_HISTORY: usize = 10;
const LOW_VOLTAGE_THRESHOLD_MV: u32 = 12000;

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

    pub fn is_low_voltage(&self) -> bool {
        crate::is_low_voltage(self.voltage_mv(), LOW_VOLTAGE_THRESHOLD_MV)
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
        let analyzer = VoltageAnalyzer::new(self.voltage_tolerance_mv);

        analyzer.trend(self.voltage_history())
    }

    pub fn voltage_stability(&self) -> VoltageStability {
        let analyzer = VoltageAnalyzer::new(self.voltage_tolerance_mv);

        analyzer.stability(self.voltage_history())
    }
}
