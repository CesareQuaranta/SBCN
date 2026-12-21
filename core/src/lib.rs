pub mod battery;
pub mod voltage_analyzer;
pub mod charging_controller;

pub fn is_low_voltage(voltage_mv: u32, threshold_mv: u32) -> bool {
    voltage_mv < threshold_mv
}
