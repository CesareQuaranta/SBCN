use sbcn_core::battery::Battery;

#[test]
fn should_detect_low_battery_voltage() {
    let battery = Battery::new(12000, 11800, 70);

    let result = battery.is_low_voltage(12000);

    assert!(result);
}

#[test]
fn should_not_detect_low_voltage_when_equal_to_threshold() {
    let battery = Battery::new(12000, 12000, 70);
    let result = battery.is_low_voltage(12000);

    assert!(!result);
}

#[test]
fn should_not_detect_low_voltage_when_above_threshold() {
    let battery = Battery::new(12000, 12600, 70);

    let result = battery.is_low_voltage(12000);

    assert!(!result);
}

#[test]
fn should_update_battery_voltage() {
    // Arrange
    let mut battery = Battery::new(12000, 12600, 70);

    // Act
    battery.update_voltage(12400);

    // Assert
    assert_eq!(battery.voltage_mv(), 12400);
    assert_eq!(battery.nominal_voltage_mv(), 12000);
    assert_eq!(battery.capacity_ah(), 70);
}

#[test]
fn should_have_no_previous_voltage_when_created() {
    // Arrange
    let battery = Battery::new(12000, 12600, 70);

    // Act
    let previous = battery.previous_voltage_mv();

    // Assert
    assert_eq!(previous, None);
}

#[test]
fn should_remember_previous_voltage() {
    // Arrange
    let mut battery = Battery::new(12000, 12600, 70);

    // Act
    battery.update_voltage(12400);

    // Assert
    assert_eq!(battery.voltage_mv(), 12400);
    assert_eq!(battery.previous_voltage_mv(), Some(12600));
}

#[test]
fn should_keep_only_the_last_previous_voltage() {
    // Arrange
    let mut battery = Battery::new(12000, 12600, 70);

    // Act
    battery.update_voltage(12400);
    battery.update_voltage(12200);
    battery.update_voltage(12500);

    // Assert
    assert_eq!(battery.voltage_mv(), 12500);
    assert_eq!(battery.previous_voltage_mv(), Some(12200));
}

use sbcn_core::battery::VoltageTrend;

#[test]
fn should_have_unknown_voltage_trend_when_created() {
    let battery = Battery::new(12000, 12600, 70);

    assert_eq!(battery.voltage_trend(), VoltageTrend::Unknown);
}

#[test]
fn should_detect_rising_voltage() {
    let mut battery = Battery::new(12000, 12400, 70);

    battery.update_voltage(12600);

    assert_eq!(battery.voltage_trend(), VoltageTrend::Rising);
}
#[test]
fn should_detect_falling_voltage() {
    let mut battery = Battery::new(12000, 12600, 70);

    battery.update_voltage(12400);

    assert_eq!(battery.voltage_trend(), VoltageTrend::Falling);
}

#[test]
fn should_detect_stable_voltage() {
    let mut battery = Battery::new(12000, 12600, 70);

    battery.update_voltage(12600);

    assert_eq!(battery.voltage_trend(), VoltageTrend::Stable);
}

#[test]
fn should_consider_small_voltage_variations_stable() {
    let mut battery = Battery::new_with_tolerance(12000, 12600, 70, 20);

    battery.update_voltage(12605);

    assert_eq!(battery.voltage_trend(), VoltageTrend::Stable);
}

#[test]
fn should_detect_rising_voltage_above_tolerance() {
    let mut battery = Battery::new_with_tolerance(12000, 12600, 70, 20);

    battery.update_voltage(12621);

    assert_eq!(battery.voltage_trend(), VoltageTrend::Rising);
}

#[test]
fn should_consider_voltage_stable_at_tolerance_boundary() {
    let mut battery = Battery::new_with_tolerance(12000, 12600, 70, 20);

    battery.update_voltage(12620);

    assert_eq!(battery.voltage_trend(), VoltageTrend::Stable);
}

#[test]
fn should_detect_falling_voltage_below_tolerance() {
    let mut battery = Battery::new_with_tolerance(12000, 12600, 70, 20);

    battery.update_voltage(12579);

    assert_eq!(battery.voltage_trend(), VoltageTrend::Falling);
}

#[test]
fn should_store_voltage_history() {
    // Arrange
    let mut battery = Battery::new(12000, 12600, 70);

    // Act
    battery.update_voltage(12500);
    battery.update_voltage(12400);

    // Assert
    assert_eq!(battery.voltage_history(), &[12600, 12500, 12400]);
}

#[test]
fn should_keep_only_last_ten_voltage_measurements() {
    // Arrange
    let mut battery = Battery::new(12000, 12000, 70);

    // Act
    for voltage in 12001..=12012 {
        battery.update_voltage(voltage);
    }

    // Assert
    assert_eq!(
        battery.voltage_history(),
        &[
            12003, 12004, 12005, 12006, 12007, 12008, 12009, 12010, 12011, 12012
        ]
    );
}

#[test]
fn should_detect_progressive_voltage_increase() {
    // Arrange
    let mut battery = Battery::new_with_tolerance(12000, 12400, 70, 20);

    // Act
    battery.update_voltage(12405);
    battery.update_voltage(12410);
    battery.update_voltage(12415);
    battery.update_voltage(12420);
    battery.update_voltage(12425);

    // Assert
    assert_eq!(battery.voltage_trend(), VoltageTrend::Rising);
}

use sbcn_core::battery::VoltageStability;

#[test]
fn should_detect_voltage_oscillation() {
    // Arrange
    let mut battery = Battery::new_with_tolerance(12000, 12400, 70, 20);

    // Act
    battery.update_voltage(12450);
    battery.update_voltage(12420);
    battery.update_voltage(12480);

    // Assert
    assert_eq!(battery.voltage_stability(), VoltageStability::Oscillating);
}

#[test]
fn should_consider_regular_increase_stable() {
    let mut battery = Battery::new_with_tolerance(12000, 12400, 70, 20);

    battery.update_voltage(12450);
    battery.update_voltage(12500);
    battery.update_voltage(12550);

    assert_eq!(battery.voltage_stability(), VoltageStability::Stable);
}

#[test]
fn should_consider_regular_decrease_stable() {
    let mut battery = Battery::new_with_tolerance(12000, 12600, 70, 20);

    battery.update_voltage(12550);
    battery.update_voltage(12500);
    battery.update_voltage(12450);

    assert_eq!(battery.voltage_stability(), VoltageStability::Stable);
}

#[test]
fn should_ignore_small_voltage_oscillations() {
    let mut battery = Battery::new_with_tolerance(12000, 12400, 70, 20);

    battery.update_voltage(12410);
    battery.update_voltage(12400);
    battery.update_voltage(12415);

    assert_eq!(battery.voltage_stability(), VoltageStability::Stable);
}

#[test]
fn should_consider_single_measurement_stable() {
    let battery = Battery::new(12000, 12600, 70);

    assert_eq!(battery.voltage_stability(), VoltageStability::Stable);
}
