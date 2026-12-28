//! Xuất ảnh các động tác để soát hình và đo thời gian vẽ: cargo run --release --example sheet -- <thư mục> [số thứ tự mèo]
use puwpet::dot;
use puwpet::follow::{Follower, Mouse};
use puwpet::pet::Pet;
use puwpet::pose::{Act, Animator};
use puwpet::render::Renderer;
use puwpet::rig::{self, VIEW};
use puwpet::settings::Size;
use std::time::Instant;

const SCALE: f32 = 2.0;

fn main() {
    let dir = std::env::args().nth(1).expect("cần thư mục xuất ảnh");
    let (w, h) = ((VIEW.0 * SCALE) as u32, (VIEW.1 * SCALE) as u32);
    let pet = std::env::args().nth(2).map_or(Pet::Siamese, |n| Pet::ALL[n.parse::<usize>().unwrap()]);
    let mut r = Renderer::new().unwrap();
    let shots: Vec<(Act, f32, f32)> = vec![
        (Act::Idle, 1.0, -2.52),
        (Act::Walk, 0.6, -2.52),
        (Act::Run, 0.5, 0.0),
        (Act::Run, 0.62, 0.0),
        (Act::Run, 0.74, 0.0),
        (Act::Run, 0.5, 1.57),
        (Act::Sit, 2.0, -2.52),
        (Act::Sit, 2.0, -0.62),
        (Act::Sleep, 9.2, -2.52),
        (Act::Sleep, 3.0, -0.62),
        (Act::Stretch, 0.8, -2.52),
        (Act::LeftPaw, 0.07, -2.52),
        (Act::LeftPaw, 0.2, -2.52),
        (Act::BothPaws, 0.2, -2.52),
        (Act::Drag, 0.6, -2.52),
        (Act::Drag, 0.8, 0.0),
        (Act::Purr, 0.9, -2.52),
        (Act::Roll, 0.45, -2.52),
        (Act::Roll, 0.6, -2.52),
        (Act::Roll, 0.75, -2.52),
        (Act::Roll, 0.9, 0.0),
        (Act::Fall, 0.4, -2.8),
        (Act::Fall, 0.95, -2.8),
        (Act::Fall, 1.6, -2.8),
        (Act::Fall, 1.6, -0.35),
        (Act::Fall, 2.6, -2.8),
        (Act::Wait, 1.0, -2.52),
        (Act::Type, 1.0, -2.52),
        (Act::Type, 1.0, -0.62),
    ];
    let mut all = vec![];
    for (act, seconds, heading) in &shots {
        let mut a = Animator::new(*heading);
        a.dog = pet.is_dog();
        a.play(*act, true);
        a.roll_speed = 7.0;
        a.travel = match act {
            Act::Run => 300.0,
            Act::Walk | Act::Drag => 90.0,
            _ => 0.0,
        };
        for _ in 0..(seconds * 120.0) as usize {
            if *act == Act::Type {
                a.strike();
            }
            a.step(1.0 / 120.0);
        }
        r.dot = match rig::touch(&a) {
            Some((x, y)) if a.pressing() => [x, y, dot::RADIUS / Size::Medium.scale(), dot::RIM / Size::Medium.scale()],
            _ => [0.0; 4],
        };
        let mut out = vec![0; (w * h * 4) as usize];
        r.draw(&a, pet, w, h, false, &mut out).unwrap();
        all.extend(out);
    }
    std::fs::write(format!("{dir}/sheet-{w}x{h}x{}.bgra", shots.len()), all).unwrap();

    r.dot = [0.0; 4];
    // Đo ở cỡ thật trên màn hình 100%.
    let scale = Size::Medium.scale();
    let (w, h) = ((VIEW.0 * scale) as u32, (VIEW.1 * scale) as u32);
    let mut out = vec![0; (w * h * 4) as usize];
    let mut cat = Follower::new(500.0, 500.0, scale);
    let mut times = vec![];
    for i in 0..240 {
        let x = 500.0 + 700.0 * (i as f32 / 40.0).sin();
        cat.step(1.0 / 60.0, Mouse { x, y: 500.0, ..Default::default() });
        let start = Instant::now();
        r.draw(&cat.anim, Pet::Siamese, w, h, false, &mut out).unwrap();
        times.push(start.elapsed().as_secs_f64() * 1000.0);
    }
    times.sort_by(f64::total_cmp);
    println!("{w}x{h}: giữa {:.2} ms, 95% dưới {:.2} ms", times[120], times[228]);
}
