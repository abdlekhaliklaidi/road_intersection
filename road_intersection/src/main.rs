mod simulation;
mod vehicle;
mod traffic_light;
mod road;

use simulation::Simulation;
use vehicle::Direction;
use sdl2::event::Event;
use sdl2::keyboard::Keycode;
use std::time::Duration;

fn main() {
    let sdl_context = sdl2::init().unwrap();
    let video_subsystem = sdl_context.video().unwrap();
    let window = video_subsystem
        .window("Road Intersection", 800, 600)
        .position_centered()
        .build()
        .unwrap();
    let mut canvas = window.into_canvas().build().unwrap();
    let mut event_pump = sdl_context.event_pump().unwrap();

    let mut sim = Simulation::new();

    'running: loop {
        for event in event_pump.poll_iter() {
            match event {
                Event::Quit { .. }
                | Event::KeyDown {
                    keycode: Some(Keycode::Escape),
                    ..
                } => break 'running,

                Event::KeyDown {
                    keycode: Some(Keycode::Up),
                    ..
                } => sim.spawn_vehicle(Direction::South),
                Event::KeyDown {
                    keycode: Some(Keycode::Down),
                    ..
                } => sim.spawn_vehicle(Direction::North),
                Event::KeyDown {
                    keycode: Some(Keycode::Left),
                    ..
                } => sim.spawn_vehicle(Direction::East),
                Event::KeyDown {
                    keycode: Some(Keycode::Right),
                    ..
                } => sim.spawn_vehicle(Direction::West),
                Event::KeyDown {
                    keycode: Some(Keycode::R),
                    ..
                } => {
                    let dir = vehicle::Direction::random();
                    sim.spawn_vehicle(dir);
                }
                _ => {}
            }
        }

        sim.update();

        canvas.set_draw_color(sdl2::pixels::Color::RGB(0, 0, 0));
        canvas.clear();
        sim.draw(&mut canvas);
        canvas.present();

        std::thread::sleep(Duration::from_millis(16));
    }
}
