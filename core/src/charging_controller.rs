use crate::battery::Battery;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChargeRequest {
    pub receiver_id: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChargingDecision {
    Grant { receiver_id: u32 },
    Deny,
}

pub struct ChargingController {
    active_receiver_id: Option<u32>,
}

impl ChargingController {
    pub fn new() -> Self {
        Self {
            active_receiver_id: None,
        }
    }

    pub fn evaluate(
        &mut self,
        battery: &Battery,
        request: &ChargeRequest,
    ) -> ChargingDecision {
        if battery.is_low_voltage() || self.active_receiver_id.is_some() {
            ChargingDecision::Deny
        } else {
            self.active_receiver_id = Some(request.receiver_id);

            ChargingDecision::Grant {
                receiver_id: request.receiver_id,
            }
        }
    }

    pub fn reevaluate(&mut self, battery: &Battery) -> Option<u32> {
        if battery.is_low_voltage() {
            self.active_receiver_id.take()
        } else {
            None
        }
    }

    pub fn release(&mut self, receiver_id: u32) -> bool {
        if self.active_receiver_id == Some(receiver_id) {
            self.active_receiver_id = None;
            true
        } else {
            false
        }
    }
}

impl Default for ChargingController {
    fn default() -> Self {
        Self::new()
    }
}