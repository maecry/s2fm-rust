//! Side-by-side contact sheet: one row per (left, right) pair, each frame scaled to 960 wide.
//! cargo run --release --features render --example contact -- <out.jpg> <left> <right> [<left> <right>]...

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [out, pairs @ ..] = args.as_slice() else {
        return Err("usage: contact <out.jpg> <left> <right>...".into());
    };
    if pairs.is_empty() || pairs.len() % 2 != 0 {
        return Err("give frames in (left, right) pairs".into());
    }
    let (w, h) = (960u32, 540u32);
    let mut sheet = image::RgbImage::new(w * 2, h * (pairs.len() / 2) as u32);
    for (i, path) in pairs.iter().enumerate() {
        let img = image::open(path).map_err(|e| format!("{path}: {e}"))?;
        let img = img
            .resize_exact(w, h, image::imageops::FilterType::Triangle)
            .into_rgb8();
        image::imageops::replace(
            &mut sheet,
            &img,
            (i as u32 % 2 * w) as i64,
            (i as u32 / 2 * h) as i64,
        );
    }
    sheet.save(out).map_err(|e| format!("{out}: {e}"))
}
