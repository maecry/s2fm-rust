# s2fm

A command-line stand-in for the parts of Source 2 Filmmaker (Deadlock CSDK 13) that the
short-video-maker pipeline needs, so sessions can be read, checked and written by scripts
instead of by hand in the SFM editor.

- **Version 1:** reads and writes SFM's session files (DMX). It converts between the binary form SFM saves and the readable keyvalues2 text form, byte for byte the same as Valve's `dmxconvert.exe`, and prints a summary of a session.
- **Version 3:** draws a session's shot to JPEG frames on the GPU (`render`), so the pipeline doesn't need SFM to make plates. Built only with the `render` cargo feature.
- **Version 2:** bakes a hero animation clip from our glTF exports into a session, so ability animations that SFM can't import (AnimGraph2 `.vnmclip`) play in SFM. It also prints a bone's keys, to check the result.

The pipeline (or a person) runs it; DMX and glTF files go in, DMX files or text come out.

Formats were taken from IDA on a copy of `dmxconvert.exe` (CDmSerializerBinary,
CDmSerializerKeyValues2) and checked against files SFM wrote; see `re/`.

## Inputs

- `s2fm convert <in.dmx> <out.dmx> [--to binary|kv2]`
  - Reads a DMX file in either encoding. The input encoding comes from its
    `<!-- dmx encoding ... -->` header.
  - `--to` defaults to the other encoding: binary in means kv2 out, and kv2 in means binary out.
  - Binary encodings read: version 9, the version SFM writes.
  - kv2 versions read: 4.
- `s2fm info <session.dmx>`
  - Reads a session in either encoding and prints its summary.
- `s2fm bake <in.dmx> <out.dmx> --gltf <file.glb> --clip <name> --animset <name> [--at <seconds>]`
  - Reads a session that already has the hero's animation set (added once in SFM).
  - `--gltf` is a binary glTF (.glb) exported from the game's model with its animations.
  - `--clip` matches an animation's full name, or its last `/` part (e.g. `ability_masterwork`).
  - `--animset` names the animation set to drive.
  - `--at` is the shot time, in seconds, where the clip starts. Default 0.
- `s2fm keys <session.dmx> <animset> <bone>...`
  - Reads a session and prints the position and orientation keys of each named bone control.
- `s2fm shot <template.dmx> <out.dmx> <shot.json>`
  - **Template:** a session SFM saved with the heroes and particle systems already added.
  - **`shot.json`:** JSON describing the shot. glTF paths in it are relative to its folder.
    - `duration` (seconds, required)
    - `map` (optional)
    - `camera`: `{position, look_at, fov}` (optional)
    - `heroes`: `[{animset, position, yaw (degrees, default 0), gltf, clips: [{clip, at, until}], motion: [{t, position, yaw}]}]`
      - `until` (optional) loops the clip from `at` until that shot time.
      - `motion` (optional) moves the hero over the shot; when present it replaces `position` and `yaw`. Entries are used in order of `t`; an entry's `yaw` defaults to 0.
      - `position` defaults to the origin.
    - `particles`: `[{animset, position, start, stop}]`
    - `resolution`: `[width, height]` in pixels (optional)
- `s2fm render <session.dmx> <out-dir> --assets <dir> [--check]`
  - Reads a session, normally one `s2fm shot` made and render_shots.py padded.
  - `--assets` is short-video-maker's `assets/` folder: the map comes from the glTF exports under `deadlock/maps/<map>/` (as the editor's preview picks them) and its look from `lights.json` there.
  - `--check` prints the frames and the camera without drawing them; it needs no GPU and no assets.

## Outputs

- **convert**
  - Writes `<out.dmx>` and prints nothing.
  - Exit code 0.
  - Binary output is version 9 and the same bytes `dmxconvert -oe binary` writes.
  - kv2 output is version 4 and the same bytes `dmxconvert -oe keyvalues2` writes.
  - The format name in the header (e.g. `sfm_session 22`) is kept.
- **info**
  - Prints to stdout and exits 0. The summary lists:
    - the session name,
    - the format and encoding,
    - the map,
    - the frame rate,
    - each shot (film clip): its start, its duration, its camera and the camera's field of view,
    - each animation set in the shot, with the model or particle system it drives,
    - the total element count.
- **bake**
  - Writes `<out.dmx>` in the input's encoding, with every other byte of the session kept as convert would write it.
  - Which bones change: each bone that the clip animates and that has a transform control of the same name in the animation set.
  - What a changed bone gets: its position and orientation logs are replaced by the clip's keys. The clip's key times are kept and moved to `--at`; there is no resampling.
  - Values:
    - glTF local translation is converted from meters to inches: `x as f64 / 0.0254`, then rounded to f32.
    - Rotation keeps its glTF value. Like every quaternion `s2fm` and dmxconvert read, it is normalized in f32 when it is read back (Source's QuaternionNormalize).
    - The root bone (the joint whose parent is not a joint, `root_motion`) also gets the glTF Y-up → Source Z-up rotation C = (.5, .5, .5, .5), in f64:
      - its rotation becomes C·q,
      - its translation is rotated by C.
    - Checked against SFM's own data: for each of the 233 bones, the rest key in the animation set's control logs equals the glTF rest value under these rules.
      - The DmeGameModel bone transforms hold a live pose and are not compared.
  - Log times are in the animation set's channels clip time (shot time − its start + its offset).
  - In ticks of 1/10000 s, computed in f64: round((at + t) × 10000) − start + offset, where `t` is the glTF key time.
  - Prints one line, then exits 0:
    `<animset>: baked <clip> (<length> s) at <at>: <n> bones[, <k> scale tracks ignored]`
  - In that line:
    - `<clip>` is the last `/` part of the animation's name.
    - `<length>` and `<at>` are printed like times (4 decimals).
    - Clip bones that have no control are skipped silently.
  - Nothing is written when bake fails.
- **shot**
  - Writes `<out.dmx>` in the template's encoding.
  - Shot and movie length:
    - The shot's and the movie clip's duration become `duration`.
    - Every channels clip is made to run from its start to the same margin past the shot's end (duration − 2·start).
  - `map` sets the movie clip's `mapname`.
  - `resolution` sets the width and height of the session's render and movie settings (what `-sfm_autolayoff` renders at) and prints `render <w>x<h>`.
  - Camera (a static camera in v3):
    - The shot camera's transform gets `position` and an orientation looking at `look_at`.
    - That orientation is Source convention: forward +X, Z up, no roll, yaw about Z times pitch about Y, with positive pitch looking down.
    - Checked against SFM's data: aiming from (−500, −500, 500) at the origin gives SFM's stored camera orientation within float rounding.
    - `fov` sets `fieldOfView`.
  - Hero:
    - Without `motion`, its `rootTransform` control gets one constant key at log time 0: `position`, and yaw as a rotation about Z.
    - With `motion`, the control gets one key per entry, at that shot time (in log time, as for bake), with that position and yaw.
    - The control and the transform it drives take the first key's values.
    - Its clips are baked in order of `at`: the first replaces the logs; each later one keeps, in every bone log it writes, the old keys outside its own time span [`at`, `at` + length] (cut at `until`).
    - A bone track left with no keys by `until` is skipped; its log keeps what it had.
    - A clip with `until` is baked again at `at + k × length` for k = 1, 2, … while that start is before `until`; keys after `until` are dropped from every copy.
    - Summary lines: `<animset>  <position>  orientation <q>` without motion, `<animset>  <n> motion keys` with it; then per clip `  baked …` as bake prints it after the set name, plus `, looped to <until> (<n> times)` for a looped clip, where `<n>` counts every play including the first.
  - Particle:
    - `controlPoint0` gets one constant key at `position`.
    - Its emitting, visible and simulating channels are off, then on from `start` to `stop`, then off. The switch takes one tick each way.
  - Ids: every element gets a new id, derived from the output file's name and its old id. This keeps the shot from colliding with its template inside SFM.
  - Output: prints one summary line per item, then exits 0.
- **render**
  - Frames: the shot's duration × the render frame rate, rounded. Frame k is shot time `offset − start + k / fps` of the shot clip's time frame, as SFM's movie export renders it (the padded frames included).
  - Size: the render settings' width × height.
  - Camera at a shot time: each attribute (the camera transform's position and orientation, the camera's fieldOfView) comes from the channel that drives it, its log sampled linearly between keys and held before the first and after the last; orientations take the shorter way and are renormalized.
    - A channel with no keys that copies a `lerp(value, lo, hi)` expression operator (SFM's scaled controls, the camera's field of view) gets `lo + (hi − lo) × value`, value sampled the same way.
    - No channel: the attribute's own value.
    - fieldOfView is horizontal, in degrees.
  - `--check` prints `<n> frames at <fps> fps from shot time <t>, <w>x<h>, map <map>`, then per frame `<k> <t>  position x y z  orientation x y z w  fov f` (k 4 digits, times 4 decimals, the rest 3), and exits 0.
  - Drawing writes `<out-dir>/test%04d.jpeg` from 0 (the names SFM's export writes, so render_shots.py handles both the same), prints one summary line (frames, size, files, triangles, textures, load and draw times) and exits 0.
  - Drawing: the map's opaque, cut-out and see-through materials with their base colour, normal, ORM and emissive textures, one sun (light_environment) and a sky/ground ambient term, fog, and the map's tone curve; 4× antialiasing. Images are judged by eye against SFM; there is no pixel test.
- **keys**
  - For each bone, prints:
    `<animset> <bone> position: <n> keys`, then `  <shot time>  x y z` per key, then the same for `orientation` with `x y z w`.
  - Numbers are printed the way kv2 prints them.

## Errors

Every error goes to stderr as `s2fm: <file>: <reason>`. Exit codes:

- Exit 2: the file has no `<!-- dmx` header. The reason is `not a DMX file`.
- Exit 2: the encoding or version is unsupported, or the data is truncated or corrupt. The reason names the problem.
- Exit 2, bake or keys:
  - `no animation named '<clip>'` (the file is the glTF),
  - `no animation set named '<name>'`,
  - `no bone control named '<bone>'`,
  - a glTF this tool can't read: not .glb, interpolation other than LINEAR, or non-float data.
- Exit 2, render: a session lookup (`session has no shot`, `shot has no camera`, `camera has no <attribute>`), `no glTF export of <map> under <assets>`, `no GPU: …`, or `this s2fm was built without the render feature` when drawing without the feature.
- Exit 2, shot: `bad shot description: <why>` or any lookup error above, reported against `shot.json`.
- Exit 1: the file can't be opened.
- Exit 64: wrong usage. The usage text goes to stderr.

## Out of scope

- **Making new sessions from nothing.** The heroes and particle systems are added once in SFM, and the session is used as the template.
- **Animated cameras in `shot`.** Its camera is static (render_shots.py keys the camera in the template instead); `render` reads keyed cameras.
- **Flex (face) animation, bone scale, bones without a control, cubic or step interpolation, and keeping a log's existing keys around the clip.** A bake replaces each log whole.
- **DMX model files** (`DMX Model ...` formats) beyond what convert handles generically.
- **Binary versions other than 9.**

## Open questions
