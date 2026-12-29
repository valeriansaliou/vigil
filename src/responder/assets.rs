// Vigil
//
// Microservices Status Page
// Copyright: 2026, Valerian Saliou <valerian@valeriansaliou.name>
// License: Mozilla Public License v2.0 (MPL v2.0)

use actix_files::NamedFile;
use std::path::{Component, Path, PathBuf};

use crate::APP_CONF;

fn resolve(base: &Path, segments: &[&str]) -> Option<PathBuf> {
    // Notice: route parameters are percent-decoded after routing, meaning that they can contain \
    //   path separators (eg. '..%2f'). Each segment must therefore be a single plain file or \
    //   folder name, otherwise it could be used to escape the assets directory (ie. path \
    //   traversal).
    let mut path = base.to_path_buf();

    for segment in segments {
        let mut components = Path::new(segment).components();

        match (components.next(), components.next()) {
            (Some(Component::Normal(name)), None) if name == *segment => path.push(name),
            _ => return None,
        }
    }

    Some(path)
}

pub fn open(segments: &[&str]) -> Option<NamedFile> {
    NamedFile::open(resolve(&APP_CONF.assets.path, segments)?).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_resolves_plain_asset_paths() {
        assert_eq!(
            resolve(Path::new("assets"), &["fonts", "open_sans", "bold.woff2"]),
            Some(PathBuf::from("assets/fonts/open_sans/bold.woff2"))
        );
    }

    #[test]
    fn it_rejects_asset_path_traversal() {
        for segment in [
            "",
            ".",
            "..",
            "../vigil.cfg",
            "../../etc/passwd",
            "/etc/passwd",
            "folder/file",
            "folder/../../file",
            "file/",
        ] {
            assert_eq!(
                resolve(Path::new("assets"), &["images", segment]),
                None,
                "file segment should be rejected: {:?}",
                segment
            );
            assert_eq!(
                resolve(Path::new("assets"), &["images", segment, "file"]),
                None,
                "folder segment should be rejected: {:?}",
                segment
            );
        }
    }
}
