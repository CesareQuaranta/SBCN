use sbcn_core::battery::Battery;

use sbcn_core::charging_controller::{
    ChargeRequest,
    ChargingController,
    ChargingDecision,
};

#[test]
fn should_grant_charging_when_energy_is_available() {
    // Arrange
    let battery = Battery::new(12000, 12600, 70);

    let mut controller = ChargingController::new();

    let request = ChargeRequest {
        receiver_id: 101,
    };

    // Act
    let decision = controller.evaluate(&battery, &request);

    // Assert
    assert_eq!(
        decision,
        ChargingDecision::Grant {
            receiver_id: 101
        }
    );
}

#[test]
fn should_deny_charging_when_battery_voltage_is_low() {
    // Arrange
    let battery = Battery::new(12000, 11800, 70);

    let mut controller = ChargingController::new();

    let request = ChargeRequest {
        receiver_id: 101,
    };

    // Act
    let decision = controller.evaluate(&battery, &request);

    // Assert
    assert_eq!(
        decision,
        ChargingDecision::Deny
    );
}

#[test]
fn should_deny_second_receiver_when_first_is_charging() {
    // Arrange
    let battery = Battery::new(12000, 12600, 70);

    let mut controller = ChargingController::new();

    let first_request = ChargeRequest {
        receiver_id: 101,
    };

    let second_request = ChargeRequest {
        receiver_id: 102,
    };

    // Act
    let first_decision =
        controller.evaluate(&battery, &first_request);

    let second_decision =
        controller.evaluate(&battery, &second_request);

    // Assert
    assert_eq!(
        first_decision,
        ChargingDecision::Grant {
            receiver_id: 101
        }
    );

    assert_eq!(
        second_decision,
        ChargingDecision::Deny
    );
}

#[test]
fn should_grant_second_receiver_after_first_releases() {
    // Arrange
    let battery = Battery::new(12000, 12600, 70);

    let mut controller = ChargingController::new();

    let first_request = ChargeRequest {
        receiver_id: 101,
    };

    let second_request = ChargeRequest {
        receiver_id: 102,
    };

    // Act
    let first_decision =
        controller.evaluate(&battery, &first_request);

    let released = controller.release(101);

    let second_decision =
        controller.evaluate(&battery, &second_request);

    // Assert
    assert_eq!(
        first_decision,
        ChargingDecision::Grant {
            receiver_id: 101
        }
    );

    assert!(released);

    assert_eq!(
        second_decision,
        ChargingDecision::Grant {
            receiver_id: 102
        }
    );
}

#[test]
fn should_not_release_another_receiver_authorization() {
    // Arrange
    let battery = Battery::new(12000, 12600, 70);
    let mut controller = ChargingController::new();

    let first_request = ChargeRequest {
        receiver_id: 101,
    };

    let second_request = ChargeRequest {
        receiver_id: 102,
    };

    // Act
    controller.evaluate(&battery, &first_request);

    let released = controller.release(102);

    let second_decision =
        controller.evaluate(&battery, &second_request);

    // Assert
    assert!(!released);

    assert_eq!(
        second_decision,
        ChargingDecision::Deny
    );
}

#[test]
fn should_not_release_when_no_receiver_is_active() {
    // Arrange
    let mut controller = ChargingController::new();

    // Act
    let released = controller.release(101);

    // Assert
    assert!(!released);
}

#[test]
fn should_revoke_charging_when_central_battery_is_low() {
    // Arrange
    let mut battery = Battery::new(12000, 12600, 70);

    let mut controller = ChargingController::new();

    let first_request = ChargeRequest {
        receiver_id: 101,
    };

    let second_request = ChargeRequest {
        receiver_id: 102,
    };

    // Act
    let first_decision =
        controller.evaluate(&battery, &first_request);

    battery.update_voltage(11800);

    let revoked_receiver = controller.reevaluate(&battery);

    let second_decision =
        controller.evaluate(&battery, &second_request);

    // Assert
    assert_eq!(
        first_decision,
        ChargingDecision::Grant {
            receiver_id: 101
        }
    );

    assert_eq!(revoked_receiver, Some(101));

    assert_eq!(
        second_decision,
        ChargingDecision::Deny
    );
}

#[test]
fn should_grant_another_receiver_after_battery_recovery() {
    // Arrange
    let mut battery = Battery::new(12000, 12600, 70);
    let mut controller = ChargingController::new();

    let first_request = ChargeRequest {
        receiver_id: 101,
    };

    let second_request = ChargeRequest {
        receiver_id: 102,
    };

    // Prima autorizzazione
    assert_eq!(
        controller.evaluate(&battery, &first_request),
        ChargingDecision::Grant {
            receiver_id: 101
        }
    );

    // La batteria entra in bassa tensione
    battery.update_voltage(11800);

    // Il controller revoca l'autorizzazione
    assert_eq!(
        controller.reevaluate(&battery),
        Some(101)
    );

    // La batteria recupera tensione
    battery.update_voltage(12600);

    // Un altro ricevitore richiede energia
    let decision = controller.evaluate(&battery, &second_request);

    // Assert
    assert_eq!(
        decision,
        ChargingDecision::Grant {
            receiver_id: 102
        }
    );
}