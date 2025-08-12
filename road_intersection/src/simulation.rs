use crate::road::Road;
use crate::vehicle::{Direction, Turn, Vehicle};
use sdl2::pixels::Color;
use sdl2::render::Canvas;
use sdl2::video::Window;
use sdl2::rect::Rect;

// pub enum GreenDirection { 
//     North, 
//     East, 
//     South,
//     West, 
// }

pub struct Simulation {
    pub north: Road,
    pub south: Road,
    pub east: Road,
    pub west: Road,
    // pub green: GreenDirection,
    // pub timer: u32,
}

impl Simulation {
    pub fn new() -> Self {
    Self {
        north: Road::new(5),
        south: Road::new(5),
        east: Road::new(5),
        west: Road::new(5),
        // green: GreenDirection::North,
        // timer: 0,
    }
}
    
    pub fn update(&mut self) {
        self.north.update();
        self.south.update();
        self.east.update();
        self.west.update();
    }

//      pub fn update(&mut self) {
//     self.timer += 1;
//     if self.timer >= 200 {
//         self.timer = 0;
//         self.green = match self.green {
//             GreenDirection::North => GreenDirection::East,
//             GreenDirection::East => GreenDirection::South,
//             GreenDirection::South => GreenDirection::West,
//             GreenDirection::West => GreenDirection::North,
//         };
//     }
// }

    pub fn spawn_vehicle(&mut self, direction: Direction) {
        let turn = Turn::random();
        let color = match turn {
            Turn::Left => Color::RGB(255, 255, 0),
            Turn::Right => Color::RGB(0, 255, 0), 
            Turn::Straight => Color::RGB(0, 0, 255),
        };

        let vehicle = Vehicle {
            x: 0,
            y: 0,
            direction,
            turn,
            color,
            speed: 2,
        };

        match direction {
            Direction::North => self.north.vehicles.push(vehicle),
            Direction::South => self.south.vehicles.push(vehicle),
            Direction::East => self.east.vehicles.push(vehicle),
            Direction::West => self.west.vehicles.push(vehicle),
        }
    }

   pub fn draw(&self, canvas: &mut Canvas<Window>) {
    canvas.set_draw_color(Color::RGB(30, 30, 30));
    
    let _ = canvas.fill_rect(Rect::new(350, 0, 50, 600));
    let _ = canvas.fill_rect(Rect::new(400, 0, 50, 600));

    let _ = canvas.fill_rect(Rect::new(0, 250, 800, 50));
    let _ = canvas.fill_rect(Rect::new(0, 300, 800, 50));

    canvas.set_draw_color(Color::RGB(255, 255, 255));
    let _ = canvas.fill_rect(Rect::new(399, 0, 2, 600));
    let _ = canvas.fill_rect(Rect::new(0, 299, 800, 2));

    for vehicle in &self.north.vehicles {
        canvas.set_draw_color(vehicle.color);
        let _ = canvas.fill_rect(Rect::new(365, 100, 20, 40));
    }

    for vehicle in &self.south.vehicles {
        canvas.set_draw_color(vehicle.color);
        let _ = canvas.fill_rect(Rect::new(415, 450, 20, 40));
    }

    for vehicle in &self.east.vehicles {
        canvas.set_draw_color(vehicle.color);
        let _ = canvas.fill_rect(Rect::new(600, 265, 40, 20));
    }

    for vehicle in &self.west.vehicles {
        canvas.set_draw_color(vehicle.color);
        let _ = canvas.fill_rect(Rect::new(150, 315, 40, 20));
    }

    self.draw_traffic_light(canvas, &self.north.light, 320, 210);
    self.draw_traffic_light(canvas, &self.south.light, 460, 370);
    self.draw_traffic_light(canvas, &self.east.light, 460, 210);
    self.draw_traffic_light(canvas, &self.west.light, 320, 370);

}

    fn draw_traffic_light(
        &self,
        canvas: &mut Canvas<Window>,
        light: &crate::traffic_light::TrafficLight,
        x: i32,
        y: i32,
    ) {
        let color = match light.state {
            crate::traffic_light::LightState::Red => sdl2::pixels::Color::RGB(255, 0, 0),
            crate::traffic_light::LightState::Green => sdl2::pixels::Color::RGB(0, 255, 0),
        };
        canvas.set_draw_color(color);
        let _ = canvas.fill_rect(Rect::new(x, y, 20, 20));
    }

}
