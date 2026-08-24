//! Style Transfer Demo — loads real images from input/ and applies 64 procedural styles.
//!
//! Reads all supported images from `input/`, resizes to a working resolution,
//! applies 64 different procedurally-generated artistic styles, and saves results
//! to `output/` as PNG files.
//!
//! Run with:
//!   cargo run --example style_transfer_demo --features "vision,gpu" --release
//!
//! GPU mode: 512×512, 64 styles, dispatched via wgpu compute shaders.
//! CPU fallback: 64×64 (when gpu feature is disabled).
//!
//! Output: output/<image_name>/style_<NN>.png (64 styles per input image)

use phi_oml::vision::task::style_transfer::StyleTransferConfig;
#[cfg(not(feature = "gpu"))]
use phi_oml::vision::task::style_transfer::MLStyleTransfer;
use std::path::{Path, PathBuf};
use std::time::Instant;

#[cfg(feature = "gpu")]
use phi_oml::vision::task::gpu_style_transfer::{GpuStyleTransfer, GPU_WIDTH, GPU_HEIGHT};

/// Working resolution — GPU uses 512×512, CPU fallback uses 64×64.
#[cfg(feature = "gpu")]
const WORK_SIZE: usize = GPU_WIDTH as usize;
#[cfg(not(feature = "gpu"))]
const WORK_SIZE: usize = 64;
const CHANNELS: usize = 3;
/// Number of procedural styles to generate.
const NUM_STYLES: usize = 64;
/// Iterations per transfer (balance quality vs speed).
const ITERATIONS: usize = 30;

fn main() {
    println!("╔══════════════════════════════════════════════════════════╗");
    #[cfg(feature = "gpu")]
    println!("║   phi-ml Style Transfer — GPU 512×512 × 64 Styles      ║");
    #[cfg(not(feature = "gpu"))]
    println!("║   phi-ml Style Transfer — CPU 64×64 × 64 Styles        ║");
    println!("╚══════════════════════════════════════════════════════════╝\n");

    let input_dir = Path::new("input");
    let output_dir = Path::new("output");

    if !input_dir.exists() {
        eprintln!("ERROR: input/ directory not found. Place images in crates/phi-oml/input/");
        std::process::exit(1);
    }

    // Collect loadable image paths (skip .avif which image crate may not support)
    let image_paths: Vec<PathBuf> = std::fs::read_dir(input_dir)
        .expect("Failed to read input/")
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| {
            matches!(
                p.extension().and_then(|e| e.to_str()),
                Some("jpg" | "jpeg" | "png" | "bmp" | "gif" | "tiff")
            )
        })
        .collect();

    if image_paths.is_empty() {
        eprintln!("ERROR: No supported images found in input/ (jpg, png, bmp, gif, tiff)");
        std::process::exit(1);
    }

    println!("Found {} input images (resizing to {}x{} for processing)", image_paths.len(), WORK_SIZE, WORK_SIZE);
    println!("Generating {} procedural styles per image", NUM_STYLES);
    println!("Total outputs: {}\n", image_paths.len() * NUM_STYLES);

    // Pre-generate all 64 style patterns
    let styles = generate_64_styles(WORK_SIZE, WORK_SIZE);

    let total_start = Instant::now();
    let mut total_transfers = 0usize;

    // Initialize GPU engine (if feature enabled)
    #[cfg(feature = "gpu")]
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("Failed to create tokio runtime");
    #[cfg(feature = "gpu")]
    let gpu_engine = {
        let config = StyleTransferConfig {
            iterations: ITERATIONS,
            learning_rate: 0.01,
            ..Default::default()
        };
        rt.block_on(GpuStyleTransfer::new(config))
            .expect("Failed to initialize GPU style transfer engine")
    };
    #[cfg(feature = "gpu")]
    println!("GPU engine initialized — dispatching at {}×{}\n", GPU_WIDTH, GPU_HEIGHT);

    for img_path in &image_paths {
        let stem = img_path.file_stem().unwrap().to_string_lossy().to_string();
        // Sanitize filename for directory
        let safe_stem: String = stem.chars().map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '_' }).collect();

        println!("━━━ {} ━━━", stem);

        // Load and resize image
        let content_data = match load_and_resize(img_path, WORK_SIZE, WORK_SIZE) {
            Ok(data) => data,
            Err(e) => {
                println!("  SKIP: {}", e);
                continue;
            }
        };

        // Create output subdirectory
        let img_output_dir = output_dir.join(&safe_stem);
        std::fs::create_dir_all(&img_output_dir).expect("Failed to create output subdir");

        // Save resized content for reference
        save_png(&content_data, WORK_SIZE, WORK_SIZE, img_output_dir.join("_content.png"));

        #[cfg(not(feature = "gpu"))]
        let shape = (WORK_SIZE, WORK_SIZE, CHANNELS);
        let img_start = Instant::now();

        for (style_idx, (style_name, style_data, config)) in styles.iter().enumerate() {
            #[cfg(feature = "gpu")]
            let result: Result<Vec<f64>, _> = {
                let _ = config; // used only in CPU path
                let style_f32: Vec<f32> = style_data.iter().map(|&v| v as f32).collect();
                let content_f32: Vec<f32> = content_data.iter().map(|&v| v as f32).collect();
                rt.block_on(gpu_engine.transfer(&style_f32, &content_f32))
                    .map(|out: Vec<f32>| out.iter().map(|&v| v as f64).collect::<Vec<f64>>())
            };

            #[cfg(not(feature = "gpu"))]
            let result: Result<Vec<f64>, _> = {
                let model = MLStyleTransfer::new(config.clone());
                model.transfer(style_data, &content_data, shape)
            };

            match result {
                Ok(output) => {
                    let filename = format!("style_{:02}_{}.png", style_idx, style_name);
                    save_png(&output, WORK_SIZE, WORK_SIZE, img_output_dir.join(&filename));
                    total_transfers += 1;
                }
                Err(e) => {
                    println!("  style_{:02} ERROR: {}", style_idx, e);
                }
            }
        }

        let elapsed = img_start.elapsed();
        println!("  64 styles applied in {:.1}s ({:.0}ms/style) → output/{}/",
            elapsed.as_secs_f64(),
            elapsed.as_secs_f64() * 1000.0 / NUM_STYLES as f64,
            safe_stem,
        );
    }

    let total_elapsed = total_start.elapsed();
    println!("\n══════════════════════════════════════════════════════════");
    println!("Done! {} style transfers in {:.1}s", total_transfers, total_elapsed.as_secs_f64());
    println!("Results in: output/");
}

// ─── Image Loading ──────────────────────────────────────────────────────────

/// Load an image file and resize to target dimensions, returning HWC f64 data in [0,1].
fn load_and_resize(path: &Path, target_w: usize, target_h: usize) -> Result<Vec<f64>, String> {
    let img = image::open(path).map_err(|e| format!("Failed to open: {}", e))?;
    let resized = img.resize_exact(target_w as u32, target_h as u32, image::imageops::FilterType::Lanczos3);
    let rgb = resized.to_rgb8();

    let mut data = vec![0.0f64; target_w * target_h * CHANNELS];
    for (i, pixel) in rgb.pixels().enumerate() {
        data[i * 3] = pixel[0] as f64 / 255.0;
        data[i * 3 + 1] = pixel[1] as f64 / 255.0;
        data[i * 3 + 2] = pixel[2] as f64 / 255.0;
    }
    Ok(data)
}

// ─── 64 Procedural Styles ───────────────────────────────────────────────────

/// Generate 64 distinct procedural style images with varying configs.
/// Returns Vec of (name, pixel_data, config).
fn generate_64_styles(w: usize, h: usize) -> Vec<(String, Vec<f64>, StyleTransferConfig)> {
    let mut styles = Vec::with_capacity(NUM_STYLES);
    let pi = std::f64::consts::PI;

    for i in 0..NUM_STYLES {
        let t = i as f64 / NUM_STYLES as f64;
        let hue_shift = t * 360.0;

        // Vary style weight logarithmically from 1e3 to 1e7
        let log_weight = 3.0 + t * 4.0;
        let style_weight = 10.0f64.powf(log_weight);

        let config = StyleTransferConfig {
            style_weight,
            content_weight: 1.0,
            iterations: ITERATIONS,
            learning_rate: 0.005 + t * 0.02,
        };

        let (name, data) = match i % 8 {
            0 => {
                // Checkerboard with varying cell size
                let cell = 4 + (i / 8) * 3;
                let name = format!("checker_{}px", cell);
                let data = gen_checkerboard(w, h, cell, hue_shift);
                (name, data)
            }
            1 => {
                // Radial gradient with hue rotation
                let name = format!("radial_hue{:.0}", hue_shift);
                let data = gen_radial(w, h, hue_shift);
                (name, data)
            }
            2 => {
                // Horizontal stripes
                let freq = 2.0 + (i as f64 / 8.0) * 2.0;
                let name = format!("hstripes_f{:.0}", freq);
                let data = gen_stripes_h(w, h, freq, hue_shift);
                (name, data)
            }
            3 => {
                // Diagonal waves
                let freq = 3.0 + (i as f64 / 8.0);
                let name = format!("diag_wave_f{:.0}", freq);
                let data = gen_diagonal_waves(w, h, freq, hue_shift);
                (name, data)
            }
            4 => {
                // Concentric rings
                let rings = 3 + i / 8;
                let name = format!("rings_{}", rings);
                let data = gen_concentric_rings(w, h, rings, hue_shift);
                (name, data)
            }
            5 => {
                // Noise-like pattern (deterministic)
                let seed = (i * 7 + 13) as u64;
                let name = format!("noise_s{}", seed);
                let data = gen_noise(w, h, seed, hue_shift);
                (name, data)
            }
            6 => {
                // Spiral pattern
                let arms = 2 + i / 16;
                let name = format!("spiral_{}arm", arms);
                let data = gen_spiral(w, h, arms, hue_shift);
                (name, data)
            }
            7 => {
                // Mosaic/Voronoi-like
                let cells = 4 + i / 8;
                let name = format!("mosaic_{}c", cells);
                let data = gen_mosaic(w, h, cells, hue_shift);
                (name, data)
            }
            _ => unreachable!(),
        };

        styles.push((name, data, config));
    }

    styles
}

// ─── Style Pattern Generators ───────────────────────────────────────────────

fn gen_checkerboard(w: usize, h: usize, cell: usize, hue: f64) -> Vec<f64> {
    let mut data = vec![0.0; w * h * 3];
    let (r1, g1, b1) = hsl_to_rgb(hue, 0.8, 0.6);
    let (r2, g2, b2) = hsl_to_rgb(hue + 180.0, 0.7, 0.3);
    for y in 0..h {
        for x in 0..w {
            let idx = (y * w + x) * 3;
            if ((x / cell) + (y / cell)) % 2 == 0 {
                data[idx] = r1; data[idx+1] = g1; data[idx+2] = b1;
            } else {
                data[idx] = r2; data[idx+1] = g2; data[idx+2] = b2;
            }
        }
    }
    data
}

fn gen_radial(w: usize, h: usize, hue: f64) -> Vec<f64> {
    let mut data = vec![0.0; w * h * 3];
    let cx = w as f64 / 2.0;
    let cy = h as f64 / 2.0;
    let max_d = (cx * cx + cy * cy).sqrt();
    for y in 0..h {
        for x in 0..w {
            let idx = (y * w + x) * 3;
            let d = ((x as f64 - cx).powi(2) + (y as f64 - cy).powi(2)).sqrt() / max_d;
            let (r, g, b) = hsl_to_rgb(hue + d * 120.0, 0.9, 0.3 + d * 0.4);
            data[idx] = r; data[idx+1] = g; data[idx+2] = b;
        }
    }
    data
}

fn gen_stripes_h(w: usize, h: usize, freq: f64, hue: f64) -> Vec<f64> {
    let mut data = vec![0.0; w * h * 3];
    let pi = std::f64::consts::PI;
    for y in 0..h {
        for x in 0..w {
            let idx = (y * w + x) * 3;
            let v = ((y as f64 * freq * pi / h as f64).sin() + 1.0) / 2.0;
            let (r, g, b) = hsl_to_rgb(hue + v * 60.0, 0.8, 0.2 + v * 0.6);
            data[idx] = r; data[idx+1] = g; data[idx+2] = b;
        }
    }
    data
}

fn gen_diagonal_waves(w: usize, h: usize, freq: f64, hue: f64) -> Vec<f64> {
    let mut data = vec![0.0; w * h * 3];
    let pi = std::f64::consts::PI;
    for y in 0..h {
        for x in 0..w {
            let idx = (y * w + x) * 3;
            let v = (((x + y) as f64 * freq * pi / w as f64).sin() + 1.0) / 2.0;
            let (r, g, b) = hsl_to_rgb(hue + v * 90.0, 0.85, 0.2 + v * 0.5);
            data[idx] = r; data[idx+1] = g; data[idx+2] = b;
        }
    }
    data
}

fn gen_concentric_rings(w: usize, h: usize, rings: usize, hue: f64) -> Vec<f64> {
    let mut data = vec![0.0; w * h * 3];
    let cx = w as f64 / 2.0;
    let cy = h as f64 / 2.0;
    let pi = std::f64::consts::PI;
    for y in 0..h {
        for x in 0..w {
            let idx = (y * w + x) * 3;
            let d = ((x as f64 - cx).powi(2) + (y as f64 - cy).powi(2)).sqrt();
            let v = ((d * rings as f64 * pi / cx).sin() + 1.0) / 2.0;
            let (r, g, b) = hsl_to_rgb(hue + v * 45.0, 0.75, 0.3 + v * 0.4);
            data[idx] = r; data[idx+1] = g; data[idx+2] = b;
        }
    }
    data
}

fn gen_noise(w: usize, h: usize, seed: u64, hue: f64) -> Vec<f64> {
    let mut data = vec![0.0; w * h * 3];
    let mut state = seed;
    for y in 0..h {
        for x in 0..w {
            let idx = (y * w + x) * 3;
            state ^= state << 13; state ^= state >> 7; state ^= state << 17;
            let v = (state as f64 / u64::MAX as f64);
            let (r, g, b) = hsl_to_rgb(hue + v * 30.0, 0.6 + v * 0.3, 0.2 + v * 0.6);
            data[idx] = r; data[idx+1] = g; data[idx+2] = b;
        }
    }
    data
}

fn gen_spiral(w: usize, h: usize, arms: usize, hue: f64) -> Vec<f64> {
    let mut data = vec![0.0; w * h * 3];
    let cx = w as f64 / 2.0;
    let cy = h as f64 / 2.0;
    let pi = std::f64::consts::PI;
    for y in 0..h {
        for x in 0..w {
            let idx = (y * w + x) * 3;
            let dx = x as f64 - cx;
            let dy = y as f64 - cy;
            let angle = dy.atan2(dx);
            let dist = (dx * dx + dy * dy).sqrt() / cx;
            let v = ((angle * arms as f64 + dist * 10.0).sin() + 1.0) / 2.0;
            let (r, g, b) = hsl_to_rgb(hue + v * 60.0, 0.8, 0.25 + v * 0.5);
            data[idx] = r; data[idx+1] = g; data[idx+2] = b;
        }
    }
    data
}

fn gen_mosaic(w: usize, h: usize, cells: usize, hue: f64) -> Vec<f64> {
    let mut data = vec![0.0; w * h * 3];
    // Generate cell centers deterministically
    let mut centers: Vec<(f64, f64, f64)> = Vec::new();
    let mut state: u64 = cells as u64 * 31 + 7;
    for _ in 0..cells {
        state ^= state << 13; state ^= state >> 7; state ^= state << 17;
        let cx = (state % w as u64) as f64;
        state ^= state << 13; state ^= state >> 7; state ^= state << 17;
        let cy = (state % h as u64) as f64;
        state ^= state << 13; state ^= state >> 7; state ^= state << 17;
        let cell_hue = hue + (state % 120) as f64;
        centers.push((cx, cy, cell_hue));
    }
    for y in 0..h {
        for x in 0..w {
            let idx = (y * w + x) * 3;
            // Find nearest center
            let mut min_dist = f64::MAX;
            let mut nearest_hue = hue;
            for &(cx, cy, ch) in &centers {
                let d = (x as f64 - cx).powi(2) + (y as f64 - cy).powi(2);
                if d < min_dist { min_dist = d; nearest_hue = ch; }
            }
            let v = (min_dist.sqrt() / (w as f64 * 0.3)).min(1.0);
            let (r, g, b) = hsl_to_rgb(nearest_hue, 0.7, 0.3 + v * 0.4);
            data[idx] = r; data[idx+1] = g; data[idx+2] = b;
        }
    }
    data
}

// ─── Color Utilities ────────────────────────────────────────────────────────

/// Convert HSL to RGB (all in 0..1 range, hue in degrees).
fn hsl_to_rgb(h: f64, s: f64, l: f64) -> (f64, f64, f64) {
    let h = ((h % 360.0) + 360.0) % 360.0;
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = l - c / 2.0;
    let (r1, g1, b1) = match h as u32 {
        0..=59 => (c, x, 0.0),
        60..=119 => (x, c, 0.0),
        120..=179 => (0.0, c, x),
        180..=239 => (0.0, x, c),
        240..=299 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    ((r1 + m).clamp(0.0, 1.0), (g1 + m).clamp(0.0, 1.0), (b1 + m).clamp(0.0, 1.0))
}

// ─── PNG Output ─────────────────────────────────────────────────────────────

fn save_png(data: &[f64], width: usize, height: usize, path: PathBuf) {
    let mut rgb_data = Vec::with_capacity(width * height * 3);
    for i in 0..(width * height) {
        let idx = i * 3;
        rgb_data.push((data[idx].clamp(0.0, 1.0) * 255.0) as u8);
        rgb_data.push((data[idx + 1].clamp(0.0, 1.0) * 255.0) as u8);
        rgb_data.push((data[idx + 2].clamp(0.0, 1.0) * 255.0) as u8);
    }
    let img = image::RgbImage::from_raw(width as u32, height as u32, rgb_data)
        .expect("Failed to create image buffer");
    img.save(&path).unwrap_or_else(|e| eprintln!("  Failed to save {}: {}", path.display(), e));
}
