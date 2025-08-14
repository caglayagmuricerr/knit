use std::fs;

pub fn cast_on_repo(git_dir: &str) -> std::io::Result<()> {
    fs::create_dir_all(format!("{}/objects", git_dir))?;
    fs::create_dir_all(format!("{}/refs/hooks", git_dir))?;
    fs::create_dir_all(format!("{}/refs/markers", git_dir))?;
    fs::write(format!("{}/HOOK", git_dir), b"ref: refs/hooks/master\n")?;
    println!("Cast On At {}", git_dir);
    Ok(())
}
