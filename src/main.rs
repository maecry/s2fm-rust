use s2fm::dmx::{Doc, Element, Value, float_text, time_text};
use s2fm::{bake, dmx, shot};
use std::process::ExitCode;

const USAGE: &str = "usage: s2fm convert <in.dmx> <out.dmx> [--to binary|kv2]
       s2fm info <session.dmx>
       s2fm bake <in.dmx> <out.dmx> --gltf <file.glb> --clip <name> --animset <name> [--at <seconds>]
       s2fm keys <session.dmx> <animset> <bone>...
       s2fm shot <template.dmx> <out.dmx> <shot.json>
       s2fm render <session.dmx> <out-dir> --assets <dir> [--check]";

enum Fail {
    Usage,
    Open(String, String),
    Bad(String, String),
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(Fail::Usage) => {
            eprintln!("{USAGE}");
            ExitCode::from(64)
        }
        Err(Fail::Open(file, why)) => {
            eprintln!("s2fm: {file}: {why}");
            ExitCode::from(1)
        }
        Err(Fail::Bad(file, why)) => {
            eprintln!("s2fm: {file}: {why}");
            ExitCode::from(2)
        }
    }
}

fn load(path: &str) -> Result<Doc, Fail> {
    let data =
        std::fs::read(path).map_err(|e| Fail::Open(path.into(), format!("cannot open: {e}")))?;
    dmx::read(&data).map_err(|e| Fail::Bad(path.into(), e))
}

fn run(args: &[String]) -> Result<(), Fail> {
    let a: Vec<&str> = args.iter().map(String::as_str).collect();
    match a.as_slice() {
        ["info", file] => {
            print!("{}", info(&load(file)?));
            Ok(())
        }
        ["convert", input, output, rest @ ..] => {
            let to = match rest {
                [] => None,
                ["--to", t @ ("binary" | "kv2")] => Some(*t),
                _ => return Err(Fail::Usage),
            };
            let doc = load(input)?;
            let binary = to.map_or(doc.encoding != "binary", |t| t == "binary");
            let bytes = if binary {
                dmx::write_binary(&doc)
            } else {
                dmx::write_kv2(&doc)
            };
            std::fs::write(output, bytes)
                .map_err(|e| Fail::Open((*output).into(), format!("cannot write: {e}")))
        }
        ["shot", template, output, desc] => {
            let mut doc = load(template)?;
            let text = std::fs::read_to_string(desc)
                .map_err(|e| Fail::Open((*desc).into(), format!("cannot open: {e}")))?;
            let base = std::path::Path::new(desc)
                .parent()
                .unwrap_or(std::path::Path::new("."));
            let name = std::path::Path::new(output)
                .file_name()
                .map_or(String::new(), |n| n.to_string_lossy().into_owned());
            let summary = shot::Shot::parse(&text)
                .and_then(|d| shot::shot(&mut doc, &d, base, &name))
                .map_err(|e| Fail::Bad((*desc).into(), e))?;
            let bytes = if doc.encoding == "binary" {
                dmx::write_binary(&doc)
            } else {
                dmx::write_kv2(&doc)
            };
            std::fs::write(output, bytes)
                .map_err(|e| Fail::Open((*output).into(), format!("cannot write: {e}")))?;
            print!("{summary}");
            Ok(())
        }
        ["render", file, out, rest @ ..] => render(file, out, rest),
        ["keys", file, set, bones @ ..] if !bones.is_empty() => {
            let doc = load(file)?;
            print!(
                "{}",
                bake::keys(&doc, set, bones).map_err(|e| Fail::Bad((*file).into(), e))?
            );
            Ok(())
        }
        ["bake", input, output, rest @ ..] => {
            let mut opt = std::collections::HashMap::new();
            for pair in rest.chunks(2) {
                match pair {
                    [k @ ("--gltf" | "--clip" | "--animset" | "--at"), v] => opt.insert(*k, *v),
                    _ => return Err(Fail::Usage),
                };
            }
            let (Some(gltf), Some(clip), Some(set)) =
                (opt.get("--gltf"), opt.get("--clip"), opt.get("--animset"))
            else {
                return Err(Fail::Usage);
            };
            let at: f64 = match opt.get("--at") {
                Some(t) => t.parse().map_err(|_| Fail::Usage)?,
                None => 0.0,
            };
            let mut doc = load(input)?;
            let data = std::fs::read(gltf)
                .map_err(|e| Fail::Open((*gltf).into(), format!("cannot open: {e}")))?;
            let clip = bake::load_clip(&data, clip).map_err(|e| Fail::Bad((*gltf).into(), e))?;
            let summary = bake::bake(&mut doc, &clip, set, at, false, None)
                .map_err(|e| Fail::Bad((*input).into(), e))?;
            let bytes = if doc.encoding == "binary" {
                dmx::write_binary(&doc)
            } else {
                dmx::write_kv2(&doc)
            };
            std::fs::write(output, bytes)
                .map_err(|e| Fail::Open((*output).into(), format!("cannot write: {e}")))?;
            println!("{summary}");
            Ok(())
        }
        _ => Err(Fail::Usage),
    }
}

/// `s2fm render`: with --check, prints the frames and camera; otherwise draws the frames as
/// `<out>/test%04d.jpeg`, the names SFM's movie export writes.
fn render(file: &str, out: &str, rest: &[&str]) -> Result<(), Fail> {
    let (assets, check) = match rest {
        ["--assets", a] => (*a, false),
        ["--assets", a, "--check"] | ["--check", "--assets", a] => (*a, true),
        _ => return Err(Fail::Usage),
    };
    let doc = load(file)?;
    if check {
        print!(
            "{}",
            s2fm::timeline::check(&doc).map_err(|e| Fail::Bad(file.into(), e))?
        );
        return Ok(());
    }
    draw(
        &doc,
        file,
        std::path::Path::new(out),
        std::path::Path::new(assets),
    )
}

#[cfg(feature = "render")]
fn draw(
    doc: &Doc,
    file: &str,
    out: &std::path::Path,
    assets: &std::path::Path,
) -> Result<(), Fail> {
    std::fs::create_dir_all(out)
        .map_err(|e| Fail::Open(out.display().to_string(), format!("cannot write: {e}")))?;
    let summary = s2fm::render::render(doc, out, assets).map_err(|e| Fail::Bad(file.into(), e))?;
    println!("{summary}");
    Ok(())
}

#[cfg(not(feature = "render"))]
fn draw(_: &Doc, file: &str, _: &std::path::Path, _: &std::path::Path) -> Result<(), Fail> {
    Err(Fail::Bad(
        file.into(),
        "this s2fm was built without the render feature".into(),
    ))
}

fn child<'a>(doc: &'a Doc, e: &Element, attr: &str) -> Option<&'a Element> {
    match e.get(attr)? {
        Value::Element(k) if *k >= 0 => doc.elements.get(*k as usize),
        _ => None,
    }
}

fn children<'a>(doc: &'a Doc, e: &Element, attr: &str) -> Vec<&'a Element> {
    match e.get(attr) {
        Some(Value::Array(_, items)) => items
            .iter()
            .filter_map(|v| match v {
                Value::Element(k) if *k >= 0 => doc.elements.get(*k as usize),
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    }
}

fn text(e: Option<&Element>, attr: &str) -> String {
    match e.and_then(|e| e.get(attr)) {
        Some(Value::Str(s)) => s.clone(),
        Some(Value::Float(f)) => float_text(*f),
        Some(Value::Time(t)) => time_text(*t),
        _ => "-".into(),
    }
}

/// Summary of a session: map, frame rate, shots with their camera and animation sets.
fn info(doc: &Doc) -> String {
    let root = &doc.elements[0];
    let clip = child(doc, root, "activeClip");
    let render = child(doc, root, "settings").and_then(|s| child(doc, s, "renderSettings"));
    let mut o = format!(
        "session  {}\nformat   {} {} ({} {})\nmap      {}\nfps      {}\n",
        clip.map_or(root.name.as_str(), |c| c.name.as_str()),
        doc.format,
        doc.format_version,
        doc.encoding,
        doc.encoding_version,
        text(clip, "mapname"),
        text(render, "frameRate"),
    );
    let tracks = clip
        .and_then(|c| child(doc, c, "subClipTrackGroup"))
        .map(|g| children(doc, g, "tracks"));
    for track in tracks.unwrap_or_default() {
        for shot in children(doc, track, "children") {
            let tf = child(doc, shot, "timeFrame");
            let cam = child(doc, shot, "camera");
            o += &format!(
                "shot     {}  start {}  duration {}  camera {}  fov {}\n",
                shot.name,
                text(tf, "start"),
                text(tf, "duration"),
                cam.map_or("-", |c| c.name.as_str()),
                text(cam, "fieldOfView"),
            );
            for set in children(doc, shot, "animationSets") {
                let target = child(doc, set, "gameModel")
                    .map(|m| text(Some(m), "modelName"))
                    .or_else(|| {
                        child(doc, set, "particle system")
                            .map(|p| text(Some(p), "particleSystemType"))
                    })
                    .unwrap_or_else(|| "-".into());
                o += &format!("  animset  {}  {}\n", set.name, target);
            }
        }
    }
    o + &format!("elements {}\n", doc.elements.len())
}
