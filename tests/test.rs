use std::fs;
use std::path::Path;

use symlink::{symlink_auto, symlink_file, symlink_dir, remove_symlink_file, remove_symlink_dir};

use tempfile::tempdir;

const TEST_FILE_CONTENTS: &'static [u8] =
    b"This file was created for the purpose of testing the symlink crate.";

// The file system structure it creates:
//
// ‹temp›
//  ├ dir1
//  │  └ file
//  └ dir2
//     └ file-symlink → either ‹temp›/dir1/file (absolute) or ../dir1/file (relative)
macro_rules! file_case {
    ($name:ident, $link:expr, $function:ident) => {
        #[test]
        fn $name() {
            let temp = tempdir().unwrap();
            let dir1 = temp.path().join("dir1");
            let dir2 = temp.path().join("dir2");
            fs::create_dir(&dir1).unwrap();
            fs::create_dir(&dir2).unwrap();
            let file_path = dir1.join("file");
            fs::write(&file_path, TEST_FILE_CONTENTS).unwrap();
            let symlink_path = dir2.join("file-symlink");

            // Create, then confirm that it’s a symlink and that reading behaves properly.
            $function($link(&file_path), &symlink_path).unwrap();
            assert!(symlink_path.symlink_metadata().unwrap().file_type().is_symlink());
            assert_eq!(fs::read(&symlink_path).unwrap(), TEST_FILE_CONTENTS);

            // Remove, then confirm it’s gone and the original is not.
            remove_symlink_file(&symlink_path).unwrap();
            assert!(!symlink_path.exists());
            assert!(file_path.exists());

            temp.close().unwrap();
        }
    }
}

file_case!(test_file,               | file_path| file_path,                 symlink_file);
file_case!(test_file_relative,      |_file_path| Path::new("../dir1/file"), symlink_file);
file_case!(test_auto_file,          | file_path| file_path,                 symlink_auto);
file_case!(test_auto_file_relative, |_file_path| Path::new("../dir1/file"), symlink_auto);

// The file system structure it creates:
//
// ‹temp›
//  ├ dir1
//  │  └ dir
//  │     └ file
//  └ dir2
//     └ dir-symlink → either ‹temp›/dir1/dir (absolute) or ../dir1/dir (relative)
macro_rules! dir_case {
    ($name:ident, $link:expr, $function:ident) => {
        #[test]
        fn $name() {
            let temp = tempdir().unwrap();
            let dir1 = temp.path().join("dir1");
            let dir2 = temp.path().join("dir2");
            fs::create_dir(&dir1).unwrap();
            fs::create_dir(&dir2).unwrap();
            let dir_path = dir1.join("dir");
            fs::create_dir(&dir_path).unwrap();
            fs::write(dir_path.join("file"), TEST_FILE_CONTENTS).unwrap();
            let symlink_path = dir2.join("dir-symlink");

            // Create, then confirm that it’s a symlink and that reading behaves properly.
            $function($link(&dir_path), &symlink_path).unwrap();
            assert!(symlink_path.symlink_metadata().unwrap().file_type().is_symlink());
            assert_eq!(fs::read(symlink_path.join("file")).unwrap(), TEST_FILE_CONTENTS);

            // Remove, then confirm it’s gone and the original is not.
            remove_symlink_dir(&symlink_path).unwrap();
            assert!(!symlink_path.exists());
            assert!(dir_path.exists());

            temp.close().unwrap();
        }
    }
}

dir_case!(test_dir,               | dir_path| dir_path,                 symlink_dir);
dir_case!(test_dir_relative,      |_dir_path| Path::new("../dir1/dir"), symlink_dir);
dir_case!(test_auto_dir,          | dir_path| dir_path,                 symlink_auto);
dir_case!(test_auto_dir_relative, |_dir_path| Path::new("../dir1/dir"), symlink_auto);
