use raylib::prelude::*;

fn main() {
    let window_size: Vector2 = Vector2::new(680.0, 480.0); 
    let (mut rl, thread) = raylib::init()
        .size(window_size.x as i32, window_size.y as i32)
        .title("Triangles In Polygons")
        .build();

    let mut draw_filled = true;
    let mut size: f32 = 100.0;
    let mut sides: f32 = 3.0;

    while !rl.window_should_close() {
        let delta = rl.get_frame_time();
        let shape: Vec<Vector2> = shape(sides as u32, size, Vector2::new(window_size.x * 0.5, window_size.y * 0.5));

        if rl.is_key_pressed(KeyboardKey::KEY_E) {
            if draw_filled {
                draw_filled = false;
            }
            else {
                draw_filled = true;
            }
        }
        sides += (rl.is_key_down(KeyboardKey::KEY_UP) as u8) as f32 * 10.0 * delta;
        sides -= (rl.is_key_down(KeyboardKey::KEY_DOWN) as u8) as f32 * 10.0* delta;
        sides = sides.clamp(3.0, 100.0);
        size += (rl.is_key_down(KeyboardKey::KEY_W) as u8) as f32 * 200.0 * delta;
        size -= (rl.is_key_down(KeyboardKey::KEY_S) as u8) as f32 * 200.0 * delta;
        size = size.clamp(60.0, 400.0);
        
        let mut d = rl.begin_drawing(&thread);
        d.clear_background(Color::WHITE);


        let shape_tri: i32 = shape.len() as i32 - 2;
        for i in 0..shape_tri {
            let vertices: [Vector2; 3] = [shape[0], shape[i as usize + 1], shape[i as usize + 2]];
            if draw_filled {
                d.draw_triangle(vertices[0], vertices[2], vertices[1], Color::BLUE);
            }
            else {
                d.draw_triangle_lines(vertices[0], vertices[1], vertices[2], Color::BLUE);
            }
        }
        d.draw_text(&format!("Sides: {}, Up to Increase, Down to Decrease", sides as u64).to_string() , 0, 0, 20, Color::BLACK);
        d.draw_text("Press E to switch from wire frame and filled." , 0, 20, 20, Color::BLACK);
        d.draw_text("W to zoom, S to back up" , 0, 40, 20, Color::BLACK);
            
    }
}

fn shape(sides: u32, mut size: f32, pos: Vector2) -> Vec<Vector2> {
    if size < 1.0 { size = 1.0 }
    let mut points:Vec<Vector2> = Vec::new();
    for i in 1..sides + 1 {
        let first_angle = (2.0 * PI as f32 ) / sides as f32;
        let mut angle:f32 = (i as f32 + 0.5) * first_angle + (PI as f32 / 2.0);
        let x: f32 = (angle.cos() * size) + pos.x;
        let y: f32 = (angle.sin() * size) + pos.y;
        points.push(Vector2::new(x, y));
    }
    points
}
