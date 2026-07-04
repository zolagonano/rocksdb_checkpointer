use rocksdb::{ColumnFamilyDescriptor, DB, Options, checkpoint::Checkpoint};

use std::env;
use std::fs;
use std::path::PathBuf;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();

    if args.len() != 3 {
        eprintln!("Usage: {} <db_path> <checkpoint_root>", args[0]);
        std::process::exit(1);
    }

    let db_path = &args[1];
    let backup_root = &args[2];

    let mut opts = Options::default();
    opts.create_if_missing(false);

    let cf_names = DB::list_cf(&opts, db_path)?;

    let cf_descriptors: Vec<_> = cf_names
        .iter()
        .map(|name| ColumnFamilyDescriptor::new(name.clone(), Options::default()))
        .collect();

    fs::create_dir_all("/tmp/rocksdb_secondary")?;
    fs::create_dir_all(backup_root)?;

    let db = DB::open_cf_descriptors_as_secondary(
        &opts,
        db_path,
        &String::from("/tmp/rocksdb_secondary"),
        cf_descriptors,
    )?;

    db.try_catch_up_with_primary()?;

    let root = PathBuf::from(backup_root);

    let current_dir = root.join("checkpoint_current");
    let prev_dir = root.join("checkpoint_prev");
    let staging_dir = root.join("checkpoint_staging");

    if staging_dir.exists() {
        fs::remove_dir_all(&staging_dir)?;
    }

    let checkpoint = Checkpoint::new(&db)?;
    checkpoint.create_checkpoint(&staging_dir)?;

    if prev_dir.exists() {
        fs::remove_dir_all(&prev_dir)?;
    }

    // this is to prevent lsyncd from re uploading everything
    if current_dir.exists() {
        fs::rename(&current_dir, &prev_dir)?;
    }

    fs::rename(&staging_dir, &current_dir)?;

    println!(
        "Checkpoint created successfully at: {}",
        current_dir.display()
    );

    Ok(())
}
