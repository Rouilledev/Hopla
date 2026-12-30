use std::{
    fs::{self, File},
    io::{self, ErrorKind},
    path::{Path, PathBuf},
};
const _RESERVED: [&str; 22] = [
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
    "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];

pub fn copy_to_temporary_folder(path_source: &str, path_destination: &str) -> std::io::Result<u64> {
    let Some(name) = Path::new(path_source).file_name().and_then(|n| n.to_str()) else {
        return Err(io::Error::new(
            ErrorKind::InvalidInput,
            "Nom de fichier invalide",
        ));
    };

    if !valid_name(name)
    {
        return Err(io::Error::new(ErrorKind::InvalidInput,"Nom de fichier invalide"));
    }

    let destination = available_path(Path::new(path_destination),name);

    let mut file_source = File::open(path_source)?;

    fs::create_dir_all(path_destination)?;

    let mut file_destination = File::create(&destination)?;

    let octets = std::io::copy(&mut file_source, &mut file_destination)?;

    Ok(octets)
}

fn valid_name(name: &str) -> bool {
    if name.is_empty()
        || name == "."
        || name == ".."
        || name.contains("/")
        || name.contains("\\")
        || name.contains(":")
    {
        return false;
    }
    let base = name.split(".").next().unwrap_or(name);
    !_RESERVED.iter().any(|r| base.eq_ignore_ascii_case(r))
}

fn available_path(folder: &Path, name: &str) -> PathBuf {
    let path = folder.join(name);

    if !path.exists() {
        return path;
    }

    let stem = path.file_stem().unwrap_or_default().to_string_lossy();
    let ext = path.extension().unwrap_or_default().to_string_lossy();

    for n in 1.. {
        let new_name = if ext.is_empty() {
            format!("{} ({})", stem, n)
        } else {
            format!("{} ({}).{}", stem, n, ext)
        };

        let new_path = folder.join(new_name);
        if !new_path.exists() {
            return new_path;
        }
    }

    unreachable!();
}

#[cfg(test)]
mod tests {
    use std::fs::remove_dir_all;

    use super::*;

    #[test]
    fn test_with_valid_name() {
        assert!(valid_name("photo.jpg"));
        assert!(valid_name("contact.jpg"));
    }
    #[test]
    fn refuse_name_with_point() {
        assert!(!valid_name("."));
        assert!(!valid_name(".."));
    }
    #[test]
    fn reject_name_with_seperators() {
        assert!(!valid_name("photo/"));
        assert!(!valid_name("photo//"));
        assert!(!valid_name("photo:"));
        assert!(!valid_name("photo\\"));
        assert!(!valid_name(""));
    }
    #[test]
    fn reject_name_with_reserved_words() {
        for reserve in _RESERVED.iter() {
            let name = format!("{}.jpg", reserve);
            assert!(!valid_name(&name));
            assert!(!valid_name(&name.to_lowercase()));
            assert!(!valid_name(reserve));
        }
    }
    #[test]
    fn add_number_when_name_is_taken() {
        let folder = std::env::temp_dir().join("hopla_test_taken");
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        File::create(folder.join("photo.jpg")).unwrap();

        let result = available_path(&folder, "photo.jpg");

        assert_eq!(result, folder.join("photo (1).jpg"));

        let _ = fs::remove_dir_all(&folder);
    }
}
