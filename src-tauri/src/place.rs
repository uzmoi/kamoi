use std::{
    io::{Cursor, ErrorKind, Read, Seek},
    path::Path,
};

use color_eyre::eyre::Result;
use nanoid::nanoid;
use tokio::fs;
use zip::ZipArchive;

pub async fn place(dst_dir: impl AsRef<Path>, content: Cursor<impl AsRef<[u8]>>) -> Result<()> {
    let tmp_dir = std::env::temp_dir().join(nanoid!(12));

    write_zip(&tmp_dir, content)?;

    fs::remove_dir_all(&dst_dir)
        .await
        .or_else(|err| match err.kind() {
            ErrorKind::NotFound => Ok(()),
            _ => Err(err),
        })?;

    fs::rename(&tmp_dir, &dst_dir).await?;

    Ok(())
}

fn write_zip(dir: &Path, content: impl Read + Seek) -> Result<()> {
    let mut archive = ZipArchive::new(content)?;
    archive.extract(dir)?;
    Ok(())
}
