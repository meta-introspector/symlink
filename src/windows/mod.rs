pub use std::os::windows::fs::{symlink_file, symlink_dir};
pub use std::fs::remove_dir as remove_symlink_dir;
use std::fs;
use std::io::{self, Error};
use std::os::windows::fs::FileTypeExt;
use std::path::Path;

#[inline]
pub fn symlink_auto<P: AsRef<Path>, Q: AsRef<Path>>(original: P, link: Q) -> io::Result<()> {
    symlink_auto_inner(original.as_ref(), link.as_ref())
}

fn symlink_auto_inner(original: &Path, link: &Path) -> io::Result<()> {
    let temp;
    let resolved_target = if original.is_relative() {
        // In creating a link from C:\path\to\link to ..\for\original,
        // the resolved target is C:\path\for\original, and that’s what we need to check.
        temp = link.parent()
            .ok_or_else(|| io::Error::new(
                io::ErrorKind::InvalidInput,
                "symlink_auto: relative target given, but the link path is a root"
            ))?
            .join(original);
        &temp
    } else {
        original
    };
    if fs::metadata(resolved_target)?.is_dir() {
        symlink_dir(original, link)
    } else {
        symlink_file(original, link)
    }
}

#[inline]
pub fn remove_symlink_auto<P: AsRef<Path>>(path: P) -> io::Result<()> {
    remove_symlink_auto_inner(path.as_ref())
}

fn remove_symlink_auto_inner(path: &Path) -> io::Result<()> {
    let file_type = path.symlink_metadata()?.file_type();
    if file_type.is_symlink_dir() {
        fs::remove_dir(path)
    } else if file_type.is_symlink_file() {
        fs::remove_file(path)
    } else {
        Err(io::Error::new(io::ErrorKind::InvalidInput, "path is not a symlink"))
    }
}
