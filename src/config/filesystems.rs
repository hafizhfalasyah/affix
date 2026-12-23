use laravel::config;
use laravel::config::filesystems::{Filesystems, LocalDisk};

#[config::section]
fn filesystems() -> Filesystems {
    let mut filesystems = Filesystems::default();

    // The default disks are mounted under `/storage`, outside `Authenticate`...
    filesystems.disks.clear();
    filesystems.add_disk("local", LocalDisk::new("storage/app/private"));

    filesystems
}
