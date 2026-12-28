//! Where finer pictures and models come from: a folder on disk, or whatever else the host has.
use std::path::PathBuf;
use std::rc::Rc;

/// Files in folders, one level deep, as `third_person/tools` makes them.
pub trait Source {
    /// The bytes of the file `name` in `folder`, if there is one.
    fn read(&self, folder: &str, name: &str) -> Option<Vec<u8>>;
    /// The names of the files in `folder`.
    fn names(&self, folder: &str) -> Vec<String>;
}

/// A source that all views can share.
#[derive(Clone)]
pub struct Files(Rc<dyn Source>);

impl Files {
    pub fn new(source: impl Source + 'static) -> Self {
        Self(Rc::new(source))
    }

    /// The files of a folder on disk.
    pub fn folder(path: PathBuf) -> Self {
        Self::new(Disk(path))
    }

    pub fn read(&self, folder: &str, name: &str) -> Option<Vec<u8>> {
        self.0.read(folder, name)
    }

    pub fn names(&self, folder: &str) -> Vec<String> {
        self.0.names(folder)
    }
}

struct Disk(PathBuf);

impl Source for Disk {
    fn read(&self, folder: &str, name: &str) -> Option<Vec<u8>> {
        std::fs::read(self.0.join(folder).join(name)).ok()
    }

    fn names(&self, folder: &str) -> Vec<String> {
        let files = std::fs::read_dir(self.0.join(folder)).into_iter().flatten();
        files
            .flatten()
            .filter_map(|file| file.file_name().into_string().ok())
            .collect()
    }
}
