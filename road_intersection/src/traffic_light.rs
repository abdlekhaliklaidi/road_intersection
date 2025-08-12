pub enum LightState {
    Red,
    Green,
}

pub struct TrafficLight {
    pub state: LightState,
    pub timer: u32,
    pub capacity: usize,
    pub current_queue: usize,
}

impl TrafficLight {
    pub fn new(capacity: usize) -> Self {
        Self {
            state: LightState::Red,
            timer: 0,
            capacity,
            current_queue: 0,
        }
    }

    pub fn update(&mut self) {
        self.timer += 1;
        if self.timer > 100 {
            self.toggle();
            self.timer = 0;
        }
    }

    fn toggle(&mut self) {
        self.state = match self.state {
            LightState::Red => LightState::Green,
            LightState::Green => LightState::Red,
        };
    }

    pub fn is_green(&self) -> bool {
        matches!(self.state, LightState::Green)
    }
}
