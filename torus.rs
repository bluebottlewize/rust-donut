use std::thread::sleep;
use std::time::Duration;

struct Point(f64, f64, f64);

struct Circle {
    radius: f64,
}
struct Torus {
    r_major: f64,
    r_minor: f64,
}

struct Canvas {
    height: u32,
    width: u32,
    k1: f64,
    k2: f64,
}

fn degrees_to_radians(degree: f64) -> f64 {
    degree * std::f64::consts::PI / 180.0
}

fn circle_point(circle: Circle, theta: f64) -> Point {
    Point(circle.radius * theta.cos(), circle.radius * theta.sin(), 0.0)
}

fn torus_point(torus:&Torus, theta:f64, phi:f64) -> Point {
    let circle = Circle {
        radius: torus.r_minor,
    };
    let mut circle = circle_point(circle, theta);
    circle.0 += torus.r_major;
    let torus = rotate_y(circle, phi);
    torus
}

fn rotate_x(point: Point, theta: f64) -> Point {
    Point (
        point.0,
        point.1 * theta.cos() - point.2 * theta.sin(),
        point.1 * theta.sin() + point.2 * theta.cos(),
    )
}

fn rotate_y(point: Point, theta: f64) -> Point {
    Point(
        point.0 * theta.cos() - point.2 * theta.sin(),
        point.1,
        point.0 * theta.sin() + point.2 * theta.cos(),
    )
}

fn rotate_z(point: Point, theta: f64) -> Point {
    Point (
        point.0 * theta.cos() - point.1 * theta.sin(),
        point.0 * theta.sin() + point.1 * theta.cos(),
        point.2,
    )
}

fn project(canvas: &Canvas, point: Point) -> Point {
    let x = (canvas.k1 * point.0) / (canvas.k2 + point.2);
    let y = (canvas.k1 * point.1) / (canvas.k2 + point.2);

    Point(x, y, 1.0 / (canvas.k1 + point.2))
}

fn translate_xy(point: &Point, x: f64, y: f64) -> Point {
    Point(point.0 + x, point.1 + y, point.2)
}

fn surface_normal(theta: f64, phi: f64) -> Point {
    let p = Point(theta.cos(), theta.sin(), 0.0);
    let p = rotate_y(p, phi);
    p
}

fn luminance(surface_normal: &Point, light_source: Point) -> f64 {
    surface_normal.0 * light_source.0 + surface_normal.1 * light_source.1 + surface_normal.2 * light_source.2
}

fn main() {

    let luminosity = ['.', ',', '-', '~', ':', ';', '=', '!', '*', '#', '$', '@'];

    let canvas = Canvas {
        height: 50,
        width: 50,
        k1: 22.0,
        k2: 7.0,
    };

    let torus = Torus {
        r_minor: 1.0,
        r_major: 3.0,
    };



    let mut rot_z = 0.0;

    loop {
        let mut grid: [[char; 50]; 50] = [[' '; 50]; 50];
        let mut zbuffer: [[f64; 50]; 50] = [[0.0; 50]; 50];

        let mut phi = 0.0;

        while phi < 360.0 {
            let mut theta = 0.0;

            while theta < 360.0 {
                let p = torus_point(&torus, degrees_to_radians(theta), degrees_to_radians(phi));
                let p = rotate_x(p, degrees_to_radians(rot_z % 360.0));
                let p = rotate_y(p, degrees_to_radians(rot_z % 360.0));
                // let p = rotate_z(p, degrees_to_radians(rot_z % 360.0));

                let p = project(&canvas, p);
                let p = translate_xy(&p, 25.0, 30.0);

                let sn = surface_normal(degrees_to_radians(theta), degrees_to_radians(phi));
                let sn = rotate_x(sn, degrees_to_radians(rot_z % 360.0));
                let sn = rotate_y(sn, degrees_to_radians(rot_z % 360.0));
                // let sn = rotate_z(sn, degrees_to_radians(rot_z % 360.0));

                let mut luminance = luminance(&sn, Point(0.0, -1.0, -1.0));
                luminance += luminance.abs();
                luminance /= 2.0;

                if luminance >= 0.0 {
                    if p.2 > zbuffer[p.0 as usize][p.1 as usize] {
                        zbuffer[p.0 as usize][p.1 as usize] = p.2;
                        let luminance_index = (luminance * 8.0) as u32;
                        grid[p.0 as usize][p.1 as usize] = luminosity[luminance_index as usize];
                    }
                }

                theta += 1.0;
            }
            phi += 1.0;
        }

        let mut y = 0;
        while y < 50 {
            let mut x = 0;
            while x < 50 {
                print!("{}", grid[x][y]);
                x += 1;
            }
            println!();
            y += 1;
        }

        rot_z += 5.0;
        sleep(Duration::from_millis(100));
        // print!("\x1B[2J\n");
        println!("\x1b[2J\x1b[H");
    }
}
