//! A small .lha archive with stored files, in the form that LhA on the Amiga writes: level 1 headers, system letter A,
//! and the protection bits in the attribute byte.
use crate::settings::DosDate;

pub struct Member<'a> { pub name: &'a [u8], pub protection: u8, pub date: DosDate, pub data: &'a [u8] }

fn crc(data: &[u8]) -> u16 {
    let table: Vec<u16> = (0..256u16).map(|i| (0..8).fold(i, |c, _| if c & 1 == 1 { c >> 1 ^ 0xA001 } else { c >> 1 })).collect();
    data.iter().fold(0, |c, b| c >> 8 ^ table[((c ^ *b as u16) & 255) as usize])
}

pub fn pack(members: &[Member]) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    for m in members {
        let size = u32::try_from(m.data.len()).map_err(|_| "an .lha can't hold a file over 4 GB")?.to_le_bytes();
        let mut h = b"-lh0-".to_vec();
        h.extend(size);
        h.extend(size);
        h.extend(m.date.0.to_le_bytes());
        h.extend([m.protection, 1, u8::try_from(m.name.len()).map_err(|_| "a name is too long for an .lha")?]);
        h.extend(m.name);
        h.extend(crc(m.data).to_le_bytes());
        h.extend([b'A', 0, 0]);
        out.push(u8::try_from(h.len()).map_err(|_| "a name is too long for an .lha")?);
        out.push(h.iter().fold(0u8, |s, b| s.wrapping_add(*b)));
        out.extend(h);
        out.extend(m.data);
    }
    out.push(0);
    Ok(out)
}
