use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use tracing::{info, warn};

const GEODATA_FILES: &[&str] = &["GeoSite.dat", "Country.mmdb", "ASN.mmdb"];

const DEFAULT_GEODATA_CANDIDATES: &[&str] = &[
    "/usr/share/concord/geodata",
    "/usr/local/share/concord-client/geodata",
];

/// Resolves the bundled geodata directory: prefers explicit `CONCORD_GEODATA_DIR`,
/// otherwise checks standard container and native install paths.
pub fn resolve_bundled_geodata_dir(configured: Option<&Path>) -> Option<PathBuf> {
    if let Some(dir) = configured {
        if dir.is_dir() {
            return Some(dir.to_path_buf());
        }
        return None;
    }
    for candidate in DEFAULT_GEODATA_CANDIDATES {
        let p = Path::new(candidate);
        if p.is_dir() {
            return Some(p.to_path_buf());
        }
    }
    None
}

/// Copies any missing (or zero-byte) geodata file from `bundled_dir` into `concord_dir`.
/// Existing non-empty files are never overwritten so user-updated databases persist.
pub fn ensure_geodata_from(bundled_dir: &Path, concord_dir: &Path) {
    if !bundled_dir.is_dir() {
        return;
    }

    for &name in GEODATA_FILES {
        let dst = concord_dir.join(name);
        if let Ok(meta) = fs::metadata(&dst) {
            if meta.len() > 0 {
                continue;
            }
        }
        let src = bundled_dir.join(name);
        if !src.is_file() {
            continue;
        }
        match copy_file_atomic(&src, &dst) {
            Ok(()) => info!("[geodata] provisioned {} from bundled data", dst.display()),
            Err(e) => warn!(
                "[geodata] copy {} -> {} failed: {e}",
                src.display(),
                dst.display()
            ),
        }
    }
}

fn copy_file_atomic(src: &Path, dst: &Path) -> io::Result<()> {
    let mut reader = fs::File::open(src)?;
    let tmp = dst.with_file_name(format!(
        "{}.tmp",
        dst.file_name()
            .map(|s| s.to_string_lossy())
            .unwrap_or_default()
    ));

    let copy_res = (|| -> io::Result<()> {
        let mut writer = fs::File::create(&tmp)?;
        io::copy(&mut reader, &mut writer)?;
        writer.sync_all()?;
        Ok(())
    })();

    if let Err(e) = copy_res {
        let _ = fs::remove_file(&tmp);
        return Err(e);
    }

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&tmp, fs::Permissions::from_mode(0o644));
    }

    if let Err(e) = fs::rename(&tmp, dst) {
        let _ = fs::remove_file(&tmp);
        return Err(e);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_ensure_geodata_copies_missing_files() {
        let src_dir = TempDir::new().unwrap();
        let dst_dir = TempDir::new().unwrap();
        let files = [
            ("GeoSite.dat", "geosite-payload"),
            ("Country.mmdb", "mmdb-payload"),
            ("ASN.mmdb", "asn-payload"),
        ];
        for (name, content) in files {
            fs::write(src_dir.path().join(name), content).unwrap();
        }

        ensure_geodata_from(src_dir.path(), dst_dir.path());

        for (name, want) in files {
            let got = fs::read_to_string(dst_dir.path().join(name)).unwrap();
            assert_eq!(got, want);
        }
    }

    #[test]
    fn test_ensure_geodata_does_not_overwrite_existing() {
        let src_dir = TempDir::new().unwrap();
        let dst_dir = TempDir::new().unwrap();
        fs::write(src_dir.path().join("GeoSite.dat"), "new-payload").unwrap();
        fs::write(dst_dir.path().join("GeoSite.dat"), "user-updated").unwrap();

        ensure_geodata_from(src_dir.path(), dst_dir.path());

        let got = fs::read_to_string(dst_dir.path().join("GeoSite.dat")).unwrap();
        assert_eq!(got, "user-updated");
    }

    #[test]
    fn test_ensure_geodata_repairs_zero_byte_file() {
        let src_dir = TempDir::new().unwrap();
        let dst_dir = TempDir::new().unwrap();
        fs::write(src_dir.path().join("ASN.mmdb"), "asn-payload").unwrap();
        fs::write(dst_dir.path().join("ASN.mmdb"), "").unwrap();

        ensure_geodata_from(src_dir.path(), dst_dir.path());

        let got = fs::read_to_string(dst_dir.path().join("ASN.mmdb")).unwrap();
        assert_eq!(got, "asn-payload");
    }

    #[test]
    fn test_ensure_geodata_tolerates_missing_dir() {
        let dst_dir = TempDir::new().unwrap();
        ensure_geodata_from(&dst_dir.path().join("does-not-exist"), dst_dir.path());
    }
}
