//! Made-up sample files for --demo and the tests.
use std::fs;
use std::io;
use std::path::PathBuf;

/// A new private folder in the temp folder (mkdtemp).
pub fn temp_folder(prefix: &str) -> io::Result<PathBuf> {
    let mut id = [0u8; 8];
    getrandom::fill(&mut id).map_err(|e| io::Error::other(e.to_string()))?;
    let path = std::env::temp_dir().join(format!("{prefix}{:016x}", u64::from_le_bytes(id)));
    let mut builder = fs::DirBuilder::new();
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder.create(&path)?;
    Ok(path)
}

fn crc32(data: &[u8]) -> u32 {
    !data.iter().fold(!0u32, |c, &b| (0..8).fold(c ^ b as u32, |c, _| (c >> 1) ^ (0xEDB8_8320 & (c & 1).wrapping_neg())))
}

/// A small gradient picture for the demo, made without any library (stored, not compressed).
fn png(top: [u8; 3], bottom: [u8; 3]) -> Vec<u8> {
    const SIZE: usize = 64;
    let mut rows = vec![];
    for y in 0..SIZE {
        rows.push(0);
        let pixel: Vec<u8> = (0..3).map(|i| (top[i] as f64 + (bottom[i] as f64 - top[i] as f64) * y as f64 / SIZE as f64) as u8).collect();
        rows.extend(pixel.repeat(SIZE));
    }
    let (a, b) = rows.iter().fold((1u32, 0u32), |(a, b), &x| {
        let a = (a + x as u32) % 65521;
        (a, (b + a) % 65521)
    });
    let len = rows.len() as u16;
    let mut zlib = vec![0x78, 0x01, 1];
    zlib.extend(len.to_le_bytes());
    zlib.extend((!len).to_le_bytes());
    zlib.extend(rows);
    zlib.extend((b << 16 | a).to_be_bytes());

    let mut head = (SIZE as u32).to_be_bytes().repeat(2);
    head.extend([8, 2, 0, 0, 0]);
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    for (kind, data) in [(&b"IHDR"[..], head), (b"IDAT", zlib), (b"IEND", vec![])] {
        out.extend((data.len() as u32).to_be_bytes());
        let body = [kind, &data].concat();
        out.extend(&body);
        out.extend(crc32(&body).to_be_bytes());
    }
    out
}

pub fn demo_folder() -> io::Result<PathBuf> {
    let folder = temp_folder("sorter-demo-")?.join("Downloads");
    fs::create_dir(&folder)?;
    let rgb = |n: usize| [(n * 67 % 200 + 40) as u8, (n * 131 % 200 + 40) as u8, (n * 29 % 200 + 40) as u8];
    for i in 0..150 {
        let name = ["holiday", "Screenshot", "portrait"][i % 3];
        fs::write(folder.join(format!("{name}-{i:03}.png")), png(rgb(i), rgb(i + 3)))?;
    }
    let exts: Vec<&str> = "mp4 mp3 pdf docx xlsx pptx zip dmg psd py ttf xyz".split(' ').collect();
    for i in 0..96 {
        let body = i.to_string().repeat((i + 1) * 500);
        fs::write(folder.join(format!("sample-{i:02}.{}", exts[i % exts.len()])), body)?;
    }
    fs::copy(folder.join("sample-02.pdf"), folder.join("sample-02 (copy).pdf"))?;
    fs::write(folder.join("setup.crdownload"), "half")?;
    Ok(folder)
}
