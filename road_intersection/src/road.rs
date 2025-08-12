use crate::traffic_light::TrafficLight;
use crate::vehicle::Vehicle;

pub struct Road {
    pub vehicles: Vec<Vehicle>,
    pub light: TrafficLight,
}

impl Road {
    pub fn new(capacity: usize) -> Self {
        Self {
            vehicles: vec![],
            light: TrafficLight::new(capacity),
        }
    }

    pub fn update(&mut self) {
        self.light.update();
    }
}
