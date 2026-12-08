use std::path::{Path, PathBuf};

use anyhow::{anyhow, Result};
use tokio::fs;

pub async fn ensure_parent(path: &Path) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).await?;
    }
    Ok(())
}

pub fn assert_safe_relative_path(relative: &str) -> Result<String> {
    let normalized = relative.replace('\\', "/");
    if normalized.is_empty() || Path::new(&normalized).is_absolute() {
        return Err(anyhow!("Invalid bundle path: {relative}"));
    }
    if normalized
        .split('/')
        .any(|segment| segment.is_empty() || segment == "." || segment == "..")
    {
        return Err(anyhow!("Unsafe bundle path: {relative}"));
    }
    Ok(normalized)
}

pub async fn write_text(path: &Path, content: &str, force: bool) -> Result<()> {
    if path.exists() && !force {
        return Err(anyhow!("File already exists: {}", path.display()));
    }
    ensure_parent(path).await?;
    fs::write(path, content).await?;
    Ok(())
}

pub async fn write_binary(path: &Path, content: &[u8], force: bool) -> Result<()> {
    if path.exists() && !force {
        return Err(anyhow!("File already exists: {}", path.display()));
    }
    ensure_parent(path).await?;
    fs::write(path, content).await?;
    Ok(())
}

pub fn join_relative(base: &Path, relative: &str) -> Result<PathBuf> {
    Ok(base.join(assert_safe_relative_path(relative)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn safe_relative_paths_are_accepted() {
        for path in ["SKILL.md", "docs/guide.md", "a/b/c.txt", "my-skill_v2.md"] {
            assert_eq!(assert_safe_relative_path(path).unwrap(), path, "{path}");
        }
    }

    #[test]
    fn backslash_separators_are_normalized() {
        assert_eq!(
            assert_safe_relative_path("docs\\guide.md").unwrap(),
            "docs/guide.md"
        );
    }

    #[test]
    fn dotdot_escape_is_rejected() {
        // zip slip / 目录逃逸：任何 ".." 段都不许出现，无论正斜杠还是反斜杠
        for path in [
            "../escape.md",
            "a/../../b.md",
            "a/../b.md",
            "..\\escape.md",
            "a\\..\\b.md",
        ] {
            assert!(
                assert_safe_relative_path(path).is_err(),
                "{path} should be rejected"
            );
        }
    }

    #[test]
    fn absolute_empty_and_dot_segments_are_rejected() {
        for path in ["", "/abs/path.md", "a//b.md", "a/./b.md", ".", "./SKILL.md"] {
            assert!(
                assert_safe_relative_path(path).is_err(),
                "{path} should be rejected"
            );
        }
    }

    #[test]
    fn join_relative_stays_inside_base() {
        let base = Path::new("/tmp/skills");
        let joined = join_relative(base, "nested/SKILL.md").unwrap();
        assert_eq!(joined, PathBuf::from("/tmp/skills/nested/SKILL.md"));
        assert!(joined.starts_with(base));
        assert!(join_relative(base, "../escape.md").is_err());
        assert!(join_relative(base, "/etc/passwd").is_err());
    }
}
