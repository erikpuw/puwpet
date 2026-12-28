//! Xuất cận cảnh phần đầu ở nhiều góc để soát hình: cargo run --release --example head -- <thư mục> [số thứ tự con thú...]
use puwpet::pet::Pet;
use puwpet::pose::{Act, Animator};
use puwpet::render::Renderer;
use puwpet::rig::{self, VIEW};
use std::f32::consts::PI;

/// Số điểm ảnh mỗi đơn vị khung xương và cạnh ô cắt quanh đầu.
const SCALE: f32 = 5.0;
const CROP: usize = 360;

fn main() {
    let mut args = std::env::args().skip(1);
    let dir = args.next().expect("cần thư mục xuất ảnh");
    let mut pets: Vec<Pet> = args.map(|n| Pet::ALL[n.parse::<usize>().unwrap()]).collect();
    if pets.is_empty() {
        pets = Pet::ALL.to_vec();
    }
    let (w, h) = ((VIEW.0 * SCALE) as usize, (VIEW.1 * SCALE) as usize);
    let mut r = Renderer::new().unwrap();
    // Chính diện, chéo, ngang, chéo sau, ngồi, ngủ, kêu.
    let shots = [
        (Act::Idle, 1.0, -1.57, false),
        (Act::Idle, 1.0, -2.52, false),
        (Act::Idle, 1.0, PI, false),
        (Act::Idle, 1.0, 2.2, false),
        (Act::Sit, 2.0, -0.95, false),
        (Act::Sleep, 3.0, -1.2, false),
        (Act::Sit, 2.0, -2.2, true),
    ];
    let mut out = vec![0; w * h * 4];
    for pet in pets {
        let mut strip = vec![0u8; CROP * shots.len() * CROP * 4];
        for (n, (act, seconds, heading, call)) in shots.iter().enumerate() {
            let mut a = Animator::new(*heading);
            a.dog = pet.is_dog();
            a.play(*act, true);
            for _ in 0..(seconds * 120.0) as usize {
                a.step(1.0 / 120.0);
            }
            if *call {
                a.gape = 1.0;
            }
            r.draw(&a, pet, w as u32, h as u32, false, &mut out).unwrap();
            let (x, y) = rig::head(&a, pet);
            let left = (w as f32 / 2.0 + x * SCALE) as isize - CROP as isize / 2;
            let top = (h as f32 / 2.0 - y * SCALE) as isize - CROP as isize * 11 / 20;
            for row in 0..CROP {
                for col in 0..CROP {
                    let (sx, sy) = (left + col as isize, top + row as isize);
                    if sx >= 0 && sy >= 0 && (sx as usize) < w && (sy as usize) < h {
                        let (from, to) = ((sy as usize * w + sx as usize) * 4, (row * CROP * shots.len() + n * CROP + col) * 4);
                        strip[to..to + 4].copy_from_slice(&out[from..from + 4]);
                    }
                }
            }
        }
        std::fs::write(format!("{dir}/head-{}-{}x{CROP}.bgra", pet as usize, CROP * shots.len()), strip).unwrap();
    }
}
