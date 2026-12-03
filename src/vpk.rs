//! Lists the files in a Valve VPK (v1/v2) directory file, e.g. Deadlock's `pak01_dir.vpk`.

fn cstr(data: &[u8], p: &mut usize) -> Result<String, String> {
    let rest = data.get(*p..).ok_or("truncated vpk")?;
    let n = rest.iter().position(|&b| b == 0).ok_or("truncated vpk")?;
    *p += n + 1;
    Ok(String::from_utf8_lossy(&rest[..n]).into_owned())
}

/// Every file path in the directory tree, as `dir/name.ext` (no leading space dir).
pub fn list(data: &[u8]) -> Result<Vec<String>, String> {
    let u32_at = |o: usize| {
        data.get(o..o + 4)
            .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize)
            .ok_or("truncated vpk")
    };
    if u32_at(0)? != 0x55aa_1234 {
        return Err("not a VPK directory file".into());
    }
    let mut p = match u32_at(4)? {
        1 => 12,
        2 => 28,
        v => return Err(format!("unsupported VPK version {v}")),
    };
    let mut out = Vec::new();
    loop {
        let ext = cstr(data, &mut p)?;
        if ext.is_empty() {
            break;
        }
        loop {
            let dir = cstr(data, &mut p)?;
            if dir.is_empty() {
                break;
            }
            loop {
                let name = cstr(data, &mut p)?;
                if name.is_empty() {
                    break;
                }
                // crc u32, preload u16, archive u16, offset u32, length u32, terminator u16
                let preload = data.get(p + 4..p + 6).ok_or("truncated vpk")?;
                p += 18 + u16::from_le_bytes([preload[0], preload[1]]) as usize;
                out.push(if dir == " " {
                    format!("{name}.{ext}")
                } else {
                    format!("{dir}/{name}.{ext}")
                });
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    #[test]
    fn lists_a_tiny_v1_tree() {
        let mut d = vec![];
        for x in [0x55aa_1234u32, 1, 0] {
            d.extend(x.to_le_bytes());
        }
        let entry = [0u8; 18]; // preload length 0
        d.extend(b"vmap_c\0maps\0dl_midtown\0");
        d.extend(entry);
        d.extend(b"\0\0txt\0 \0readme\0");
        d.extend(entry);
        d.extend(b"\0\0\0");
        assert_eq!(
            super::list(&d),
            Ok(vec!["maps/dl_midtown.vmap_c".into(), "readme.txt".into()])
        );
        assert!(super::list(b"nope").is_err());
    }
}
