pub mod battery;
pub mod voltage_analyzer;

pub fn is_low_voltage(voltage_mv: u32, threshold_mv: u32) -> bool {
    voltage_mv < threshold_mv
}
