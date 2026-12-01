use crate::common::TestResult;
use rouge_render::headless::{Headless, headless_gpu};
use rouge_render::{Gpu, Viewport, Warmup};
use std::error::Error;
use std::fs::{read, read_dir, write};
use std::io::Error as IoError;
use std::path::{Path, PathBuf};
use tempfile::tempdir;
use wgpu::Features;

#[test]
fn a_pipeline_cache_is_saved_only_where_the_backend_supports_one() -> TestResult {
    let dir = tempdir()?;
    let gpu = warmed(dir.path())?;
    gpu.save_pipeline_cache()?;

    let supported = gpu.device.features().contains(Features::PIPELINE_CACHE);
    assert_eq!(cached_files(dir.path())?.len(), usize::from(supported));
    Ok(())
}

#[test]
fn a_saved_pipeline_cache_seeds_the_next_launch() -> TestResult {
    let dir = tempdir()?;
    warmed(dir.path())?.save_pipeline_cache()?;
    let before = cached_files(dir.path())?;

    let relaunched = warmed(dir.path())?;
    relaunched.save_pipeline_cache()?;
    assert_eq!(cached_files(dir.path())?, before, "the same file is reused");
    Ok(())
}

#[test]
fn a_corrupt_pipeline_cache_is_discarded_and_rebuilt() -> TestResult {
    let dir = tempdir()?;
    warmed(dir.path())?.save_pipeline_cache()?;
    for file in cached_files(dir.path())? {
        write(file, b"not a pipeline cache")?;
    }

    let relaunched = warmed(dir.path())?;
    relaunched.save_pipeline_cache()?;
    for file in cached_files(dir.path())? {
        assert_ne!(read(file)?, b"not a pipeline cache");
    }
    Ok(())
}

#[test]
fn saving_without_a_pipeline_cache_does_nothing() -> TestResult {
    headless_gpu()?.save_pipeline_cache()?;
    Ok(())
}

fn warmed(dir: &Path) -> Result<Gpu, Box<dyn Error>> {
    let gpu = headless_gpu()?.with_pipeline_cache(dir);
    let mut headless = Headless::with_gpu(gpu.clone(), Viewport::new(16, 16, 1.0));
    headless.warm(&Warmup::builtin());
    Ok(gpu)
}

fn cached_files(dir: &Path) -> Result<Vec<PathBuf>, IoError> {
    let mut files = read_dir(dir)?
        .map(|entry| Ok(entry?.path()))
        .collect::<Result<Vec<_>, IoError>>()?;
    files.sort();
    Ok(files)
}
