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
    let mut position: Vector2 = Vector2::new(window_size.x * 0.5, window_size.y * 0.5);
    let mut clamp: Vector4 = Vector4::new(1.0,1.0, 1.0, 1.0);
    let shape_clamp: Vector2 = Vector2::new(distance_one_dim(clamp.x, clamp.y), distance_one_dim(clamp.z, clamp.w));

    while !rl.window_should_close() {
        let delta = rl.get_frame_time();
        let shape: Vec<Vector2> = shape(sides as u32, size, position);

        if rl.is_key_pressed(KeyboardKey::KEY_R) {
            if draw_filled {
                draw_filled = false;
            }
            else {
                draw_filled = true;
            }
        }

        let size_max = 400.0;

        let speed = (size_max + 20.0 - size).abs() * 4.0;

        sides += (rl.is_key_down(KeyboardKey::KEY_UP) as i8 - rl.is_key_down(KeyboardKey::KEY_DOWN) as i8) as f32 * 10.0* delta;
        sides = sides.clamp(3.0, 100.0);
        size += (rl.is_key_down(KeyboardKey::KEY_Q) as i8 - rl.is_key_down(KeyboardKey::KEY_E) as i8) as f32 * 200.0 * delta;
        size = size.clamp(60.0, size_max);

        
        position = Vector2::new(
            position.x.clamp(shape_clamp.x, window_size.x - shape_clamp.x) + 
            ((rl.is_key_down(KeyboardKey::KEY_D) as i8 - rl.is_key_down(KeyboardKey::KEY_A) as i8) as f32 * speed * delta),
            position.y.clamp(shape_clamp.y,window_size.y - shape_clamp.y) + 
            ((rl.is_key_down(KeyboardKey::KEY_S) as i8 - rl.is_key_down(KeyboardKey::KEY_W) as i8) as f32 * speed * delta)
        );
        
        let mut d = rl.begin_drawing(&thread);
        d.clear_background(Color::WHITE);


        let shape_tri: i32 = shape.len() as i32 - 2;

        // Storing the opposite of each values purpse allows the min and max logic to work properly
        clamp = Vector4::new(f32::MAX, f32::MIN, f32::MAX, f32::MIN);

        for i in 0..shape_tri {
            let vertices: [Vector2; 3] = [shape[0], shape[i as usize + 1], shape[i as usize + 2]];
            clamp =  Vector4::new(
                clamp.x.min(vertices[0].x).min(vertices[1].x).min(vertices[2].x),
                clamp.y.max(vertices[0].x).max(vertices[1].x).max(vertices[2].x),
                clamp.z.min(vertices[0].y).min(vertices[1].y).min(vertices[2].y),
                clamp.w.max(vertices[0].y).max(vertices[1].y).max(vertices[2].y)
            );
            
            if draw_filled {
                d.draw_triangle(vertices[0], vertices[2], vertices[1], Color::BLUE);
            }
            else {
                d.draw_triangle_lines(vertices[0], vertices[1], vertices[2], Color::BLUE);
            }
        }
        let shape_clamp = Vector2::new(distance_one_dim(clamp.x, clamp.y), distance_one_dim(clamp.z, clamp.w));
        d.draw_text(&format!("Sides: {}, Up to Increase, Down to Decrease", sides as u64).to_string() , 0, 0, 10, Color::BLACK);
        d.draw_text("Press R to switch from wire frame and filled." , 0, 10, 10, Color::BLACK);
        d.draw_text("Q to zoom, E to back up" , 0, 20, 10, Color::BLACK);
        d.draw_text(&format!("{}, {}", shape_clamp.x, shape_clamp.y) , 0, 30, 10, Color::BLACK);
        d.draw_text(&format!("{}, {}, {}, {}", clamp.x as i64, clamp.y as i64, clamp.z as i64, clamp.w as i64) , 0, 40, 10, Color::BLACK);
            
    }
}

fn shape(sides: u32, mut size: f32, pos: Vector2) -> Vec<Vector2> {
    if size < 1.0 { size = 1.0 }
    let mut points:Vec<Vector2> = Vec::new();
    for i in 1..sides + 1 {
        let first_angle = (2.0 * PI as f32 ) / sides as f32;
        let angle:f32 = (i as f32 + 0.5) * first_angle + (PI as f32 / 2.0);
        let x: f32 = (angle.cos() * size) + pos.x;
        let y: f32 = (angle.sin() * size) + pos.y;
        points.push(Vector2::new(x, y));
    }
    points
}

fn distance_one_dim(x: f32 , y: f32) -> f32{
    (y-x).abs()
}
