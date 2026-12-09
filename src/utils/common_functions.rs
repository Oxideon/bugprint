// use std::{
//     fs::{self, OpenOptions},
//     io::{self, Error, Write},
//     path::Path,
// };
//
// pub fn create_folder(folder_name: &str, folder_path: &str) -> Result<(), Error> {
//     let target = Path::new(folder_path).join(folder_name);
//     fs::create_dir_all(target)
// }
//
// pub fn write_in_file(file_name: &str, file_path: &str) -> Result<(), Error> {
//     let dir = Path::new(file_path);
//     fs::create_dir_all(dir)?;
//
//     let target = dir.join(file_name);
//
//     let mut file = OpenOptions::new()
//         .write(true)
//         .create_new(true)
//         .open(&target)
//         .map_err(|err| {
//             if err.kind() == io::ErrorKind::AlreadyExists {
//                 Error::new(
//                     io::ErrorKind::AlreadyExists,
//                     format!("File already exists: {}", target.display()),
//                 )
//             } else {
//                 err
//             }
//         })?;
//
//     file.write_all(b"")?;
//     Ok(())
// }
