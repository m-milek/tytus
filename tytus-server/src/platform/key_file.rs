use std::{
    fs::{self, Permissions},
    io::{self, ErrorKind, Write},
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
};

use thiserror::Error;
use uuid::Uuid;
use zeroize::Zeroizing;

use crate::platform::crypto::{KEY_LEN, MasterKey};

const VERSION: u8 = 1;
const NODE_ID_LEN: usize = 16;
const FILE_LEN: usize = 1 + NODE_ID_LEN + KEY_LEN;

#[derive(Debug, Error)]
pub enum KeyFileError {
    #[error("cannot access key file {path}: {source}")]
    Io { path: PathBuf, source: io::Error },
    #[error("key file {0} has an invalid format")]
    InvalidFormat(PathBuf),
}

pub fn write(path: &Path, node_id: Uuid, master_key: &MasterKey) -> Result<(), KeyFileError> {
    let io_error = |source| KeyFileError::Io {
        path: path.to_owned(),
        source,
    };

    let mut key_file_bytes = Zeroizing::new([0u8; FILE_LEN]);
    key_file_bytes[0] = VERSION;
    key_file_bytes[1..1 + NODE_ID_LEN].copy_from_slice(node_id.as_bytes());
    key_file_bytes[1 + NODE_ID_LEN..].copy_from_slice(master_key.as_bytes());

    let dir = match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent,
        _ => Path::new("."),
    };

    let mut file = tempfile::Builder::new()
        .permissions(Permissions::from_mode(0o600))
        .tempfile_in(dir)
        .map_err(io_error)?;
    file.write_all(key_file_bytes.as_slice())
        .map_err(io_error)?;
    file.as_file().sync_all().map_err(io_error)?;
    file.persist(path).map_err(|e| io_error(e.error))?;
    Ok(())
}

pub fn read(path: &Path) -> Result<Option<(Uuid, MasterKey)>, KeyFileError> {
    let key_file_bytes = match fs::read(path) {
        Ok(key_file_bytes) => Zeroizing::new(key_file_bytes),
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        Err(source) => {
            return Err(KeyFileError::Io {
                path: path.to_owned(),
                source,
            });
        }
    };

    if key_file_bytes.len() != FILE_LEN || key_file_bytes[0] != VERSION {
        return Err(KeyFileError::InvalidFormat(path.to_owned()));
    }

    let node_id_bytes: [u8; NODE_ID_LEN] = key_file_bytes[1..1 + NODE_ID_LEN]
        .try_into()
        .expect("slice has the node ID length");

    let mut key_bytes = Zeroizing::new([0u8; KEY_LEN]);
    key_bytes.copy_from_slice(&key_file_bytes[1 + NODE_ID_LEN..]);

    let node_id = Uuid::from_bytes(node_id_bytes);

    Ok(Some((node_id, MasterKey::from_bytes(&key_bytes))))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_written_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("tytus.key");
        let node_id = Uuid::new_v4();
        let master_key = MasterKey::generate();

        write(&path, node_id, &master_key).unwrap();
        let (read_id, read_key) = read(&path).unwrap().unwrap();

        assert_eq!(read_id, node_id);
        assert!(read_key == master_key);
    }

    #[test]
    fn only_owner_can_read() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("tytus.key");

        write(&path, Uuid::new_v4(), &MasterKey::generate()).unwrap();

        let mode = fs::metadata(&path).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
    }

    #[test]
    fn missing_file_is_none() {
        let dir = tempfile::tempdir().unwrap();
        assert!(read(&dir.path().join("tytus.key")).unwrap().is_none());
    }

    #[test]
    fn rejects_invalid_format() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("tytus.key");
        fs::write(&path, b"not a key").unwrap();

        let result = read(&path);
        assert!(matches!(result, Err(KeyFileError::InvalidFormat(_))));
    }
}
