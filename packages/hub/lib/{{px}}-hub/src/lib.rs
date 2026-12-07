//! {{px}}'s published artifacts: a [`catalog`] of what can be downloaded, each with its SHA-256,
//! and [`fetch`], which downloads into the user cache and verifies it. The download, the cache and
//! the checks are kitchen-downloads' (every neuro-kitchen app's); the catalog is {{px}}'s own. The
//! only network access of the library (SECURITY.md): nothing else downloads.

use kitchen_downloads::{Artifact, Hub};

/// The environment variable that moves the cache (`${{PX}}_MODELS`, else `$XDG_CACHE_HOME/{{px}}/hub`).
pub const CACHE_ENV: &str = "{{PX}}_MODELS";

/// Everything {{px}} can download. Add an entry with the file's SHA-256 (`sha256sum`) and size.
pub fn catalog() -> Vec<Artifact> {
    vec![
        // Artifact {
        //     id: "family/name".into(),
        //     family: "family".into(),
        //     file_name: "weights.safetensors".into(),
        //     uri: "hf://org/repo/weights.safetensors".into(),
        //     sha256: "…".into(),
        //     bytes: 0,
        // },
    ]
}

/// {{px}}'s cache.
pub fn hub() -> Hub {
    Hub::for_app("{{px}}", CACHE_ENV)
}

/// The artifact called `id`, or why there is none.
pub fn artifact(id: &str) -> Result<Artifact, String> {
    catalog().into_iter().find(|a| a.id == id).ok_or_else(|| format!("no artifact '{id}' in the catalog"))
}

/// The local path of `id`: downloaded and verified on first use, from the cache afterwards.
pub fn fetch(id: &str, progress: &mut dyn FnMut(u64, u64)) -> Result<std::path::PathBuf, String> {
    hub().pull(&artifact(id)?, progress, None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_entries_are_unique_and_well_formed() {
        let catalog = catalog();
        for (i, a) in catalog.iter().enumerate() {
            assert!(catalog[..i].iter().all(|b| b.id != a.id), "{} twice", a.id);
            assert!(
                a.sha256.len() == 64 && a.sha256.chars().all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()),
                "{}: sha256",
                a.id
            );
        }
        assert!(artifact("nope").is_err());
    }
}
