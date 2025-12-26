use chrono::DateTime;
use chrono::offset::Local;
use humansize::{DECIMAL, format_size};
use std::fs::{self, Metadata};
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};

pub fn walk_directory_tree(
    dir: &Path,
    max_depth: u32,
    callback: &mut impl FnMut(&PathBuf),
) -> std::io::Result<()> {
    walk_directory_tree_internal(dir, max_depth, 0, callback)
}

fn walk_directory_tree_internal(
    dir: &Path,
    max_depth: u32,
    current_depth: u32,
    callback: &mut impl FnMut(&PathBuf),
) -> std::io::Result<()> {
    if current_depth >= max_depth {
        return Ok(());
    }

    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();

        if path.is_dir() {
            walk_directory_tree_internal(&path, max_depth, current_depth + 1, callback)?;
        } else if path.is_file() {
            callback(&path);
        }
    }

    Ok(())
}

pub fn stat_file(path: &PathBuf) -> std::io::Result<()> {
    let metadata = match fs::metadata(path).ok() {
        Some(s) => s,
        None => {
            eprintln!("Could not stat file");
            return Ok(());
        }
    };

    let file_name = path.to_str().expect("failed to convert path to string");
    let file_size = format_size(metadata.len(), DECIMAL);
    let permissions = create_permission_string(&metadata);
    let created_system_time = metadata.created()?;
    let accessed_system_time = metadata.accessed()?;
    let modified_system_time = metadata.modified()?;
    let created_time: DateTime<Local> = created_system_time.into();
    let accessed_time: DateTime<Local> = accessed_system_time.into();
    let modified_time: DateTime<Local> = modified_system_time.into();
    let owner = metadata.uid();
    let group = metadata.gid();

    println!(
        "
Filename: {}
    Size: {}
   Owner: {}
   Group: {}
   Perms: {}
 Created: {}
Accessed: {}
Modified: {}
",
        file_name, file_size, owner, group, permissions, created_time, accessed_time, modified_time
    );

    Ok(())
}

fn create_permission_string(meta: &Metadata) -> String {
    let permissions_only = meta.permissions().mode() & 0o777;
    let mut formatted_permissions = String::new();

    if meta.is_dir() {
        formatted_permissions.push('d');
    } else {
        formatted_permissions.push('-');
    }

    let octal = format!("{:03o}", permissions_only);

    for c in octal.chars() {
        formatted_permissions.push_str(&octal_to_string(c));
    }

    formatted_permissions.push_str(&format!(" ({})", octal));

    formatted_permissions
}

fn octal_to_string(c: char) -> String {
    match c {
        '0' => String::from("---"),
        '1' => String::from("--x"),
        '2' => String::from("-w-"),
        '3' => String::from("-wx"),
        '4' => String::from("r--"),
        '5' => String::from("r-x"),
        '6' => String::from("rx-"),
        '7' => String::from("rwx"),
        _ => String::from("Unknown"),
    }
}
