use sha2::{Sha256, Digest};
use flate2::write::ZlibEncoder;
use flate2::Compression;
use std::io::Write;
use std::path::Path;

pub fn hash_object(data: &[u8], obj_type: &str) -> std::io::Result<String> {
    let header = format!("{} {}\0", obj_type, data.len());

    /* println!("Header: {}", header);  */
    let store = [header.as_bytes(), data].concat();

    let mut hasher = Sha256::new();
    hasher.update(&store);
    let hash = format!("{:x}", hasher.finalize());

    let dir = &hash[..2];
    let file = &hash[2..];
    let objects_dir = Path::new(".git").join("objects").join(dir);
    std::fs::create_dir_all(&objects_dir)?;
    let object_file = objects_dir.join(file);
    let mut encoder = ZlibEncoder::new(
        std::fs::File::create(object_file)?,
        Compression::default(),
    );
    encoder.write_all(&store)?;
    encoder.finish()?;

    Ok(hash)
}
