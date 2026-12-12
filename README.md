# s2fm

A command-line stand-in for the parts of Source 2 Filmmaker (Deadlock) that a scripted
video pipeline needs: read, check and write SFM session files (DMX), bake hero animations
into them, and draw a session's shot to frames on the GPU without opening SFM.

## Build

```sh
cargo build --release                    # the CLI: DMX tools only, few dependencies
cargo build --release --features render  # adds `s2fm render` (wgpu)
```

## Commands

```text
s2fm info    <session.dmx>
s2fm convert <in.dmx> <out.dmx> [--to binary|kv2]
s2fm shot    <template.dmx> <out.dmx> <shot.json>
s2fm bake    <in.dmx> <out.dmx> --gltf <file.glb> --clip <name> --animset <name> [--at <seconds>]
s2fm keys    <session.dmx> <animset> <bone>...
s2fm render  <session.dmx> <out-dir> --assets <dir> [--check]
```

- `convert` turns SFM's binary DMX into keyvalues2 text and back, byte for byte matching
  Valve's `dmxconvert.exe`.
- `shot` builds a session from a template and a shot description (`shot.json`).
- `bake` writes a glTF animation clip into a session's animation set. Use it for clips that
  SFM can't import. `keys` prints a bone's keys so you can check the result.
- `render` draws the session's shot as `<out-dir>/test%04d.jpeg`, the names SFM's movie
  export uses. `--check` prints the frames and camera without drawing.
  - Set `S2FM_FRAMES=6,990` to draw only those frames.
  - `--assets` is a folder of Source2Viewer glTF/PNG exports of the maps, models and
    materials the session uses. The game's files are not included here.
  - For the Rat King's cloak, dump the model's PHYS block with Source2Viewer CLI
    (`-b PHYS`), then run `python tools/export_cloth.py phys.txt cloak_vm ratking.cloth.json`.
    Place the JSON beside `ratking.glb`. When the session enables procedural bones,
    the renderer applies the exported rod lengths and attachment limits to the keyed pose.
  - For the banner flag, dump the PHYS block of `ratking_ult_diorama.vmdl_c` and run
    `python tools/export_cloth.py phys.txt banner_vm ratking_ult_diorama.cloth.json`.
    Place it beside the diorama GLB. The renderer replays the flag from the start of the
    shot when you export selected frames or seek in the viewport.

## Short Video Maker integration

Build with `cargo build --release --features render --locked`. In the companion
`short-video-maker` checkout, the spotlight plate scripts use this binary by default.
Set the `S2FM` environment variable to the full executable path if the renderer
checkout is outside `G:\Projects\S2FM-rust`. From the video-maker checkout:

```powershell
python tools/sfm/render_shots.py projects/ratking-spotlight --source ratking-swarm --draft
```

The pipeline publishes JPEG plates starting at frame 4 and matching tracking JSON.
Use `--engine sfm --output <separate-directory>` to generate native comparison plates.
Rat King's armor-break flash, sparks and detached shield piece are implemented.
The shield piece reduced mean grid error from 0.12126121 to 0.12036165 across
15 sampled armor frames. The cape silhouette still differs on frame 488, and
visual parity across the five guide shots is unverified.

## Editor

`editor/` holds `s2fm-editor`, an SFM-style GUI (egui) for editing `shot.json`. It is a
separate crate:

```sh
cd editor && cargo run --release -- [shot.json] [--template <template.dmx>]
```

## Status

The DMX reader and writer match SFM's output. The renderer reproduces SFM's lighting,
materials and the particle effects the pipeline uses, but it is not pixel-identical yet.
Work continues against SFM reference frames.

Formats and constants come from SFM's and the game's own binaries and shaders: see `re/`
and `spec/SPEC.md`.

## Tests

```sh
cargo test
cargo test --features render
```

## License

MIT, see [LICENSE](LICENSE). Not affiliated with Valve. Deadlock and Source 2 are Valve's.
