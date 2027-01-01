//! Download mirrors for mainland China.
//!
//! Every URL keeps the official address as its last fallback. Mirrors only change where the
//! bytes come from: callers still verify the official size and hash (SHA-1 or SHA-256) before
//! using a file, so a wrong mirror response can never be installed.

/// Public GitHub reverse proxies. Each is prepended to the complete GitHub URL.
/// ghfast.top refuses `api.github.com` ("Invalid input."), so the API has its own list;
/// gh-proxy.com is kept as a fallback but was slow for large release assets.
const GITHUB_MIRRORS: [&str; 3] = [
    "https://cdn.gh-proxy.com/",
    "https://ghfast.top/",
    "https://gh-proxy.com/",
];
const GITHUB_API_MIRRORS: [&str; 2] = ["https://cdn.gh-proxy.com/", "https://gh-proxy.com/"];

/// Versions of Mojang's hosts are mirrored by BMCLAPI, a long-running mirror used by Chinese
/// Minecraft launchers.
const BMCLAPI: &str = "https://bmclapi2.bangbang93.com";

/// Ordered download candidates for `url`: mainland-friendly mirrors first, the original last.
/// URLs with no known mirror get a one-element list containing `url` itself.
pub fn candidates(url: &str) -> Vec<String> {
    let mut out = Vec::new();
    let rest = url.strip_prefix("https://");
    if let Some(rest) = rest {
        let host = rest.split('/').next().unwrap_or("");
        if host == "api.github.com" {
            for prefix in GITHUB_API_MIRRORS {
                out.push(format!("{prefix}{url}"));
            }
        } else if host == "github.com"
            || host == "raw.githubusercontent.com"
            || host == "codeload.github.com"
            || host == "gist.githubusercontent.com"
            || host.ends_with(".githubusercontent.com")
        {
            for prefix in GITHUB_MIRRORS {
                out.push(format!("{prefix}{url}"));
            }
        } else if host == "api.modrinth.com" {
            // MCIM mirrors Modrinth and CurseForge metadata and files in mainland China with the
            // same paths and response shapes as upstream (mod.mcimirror.top).
            out.push(url.replacen(
                "https://api.modrinth.com",
                "https://mod.mcimirror.top/modrinth",
                1,
            ));
        } else if host == "cdn.modrinth.com" {
            out.push(url.replacen("https://cdn.modrinth.com", "https://mod.mcimirror.top", 1));
        } else if host == "api.curseforge.com" {
            out.push(url.replacen(
                "https://api.curseforge.com",
                "https://mod.mcimirror.top/curseforge",
                1,
            ));
        } else if host == "edge.forgecdn.net" || host == "mediafilez.forgecdn.net" {
            // MCIM's CurseForge file CDN keeps the `/files/<id1>/<id2>/<name>` path.
            let at = url.find("://").map_or(0, |i| i + 3) + host.len();
            out.push(format!("https://mod.mcimirror.top{}", &url[at..]));
        }
    }
    if let Some(mapped) = mojang_candidate(url) {
        out.push(mapped);
    }
    if !out.iter().any(|candidate| candidate == url) {
        out.push(url.to_owned());
    }
    out
}

fn mojang_candidate(url: &str) -> Option<String> {
    let rest = url.strip_prefix("https://")?;
    if let Some(path) = rest.strip_prefix("piston-meta.mojang.com/") {
        return Some(format!("{BMCLAPI}/{path}"));
    }
    if let Some(path) = rest.strip_prefix("piston-data.mojang.com/") {
        return Some(format!("{BMCLAPI}/{path}"));
    }
    if let Some(path) = rest.strip_prefix("launchermeta.mojang.com/") {
        return Some(format!("{BMCLAPI}/{path}"));
    }
    if let Some(path) = rest.strip_prefix("launcher.mojang.com/") {
        return Some(format!("{BMCLAPI}/{path}"));
    }
    if let Some(path) = rest.strip_prefix("libraries.minecraft.net/") {
        return Some(format!("{BMCLAPI}/maven/{path}"));
    }
    if let Some(path) = rest.strip_prefix("resources.download.minecraft.net/") {
        return Some(format!("{BMCLAPI}/assets/{path}"));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn github_urls_try_mirrors_then_official() {
        let url = "https://github.com/AngelAuraMC/angelauramc-openjdk-build/releases/download/download_jre25/jre25-android-arm64.tar.xz";
        let got = candidates(url);
        assert_eq!(got.last().unwrap(), url);
        assert_eq!(got.len(), GITHUB_MIRRORS.len() + 1);
        assert_eq!(got[0], format!("{}{url}", GITHUB_MIRRORS[0]));
        assert!(got.iter().all(|u| u.starts_with("https://")));
    }

    #[test]
    fn github_api_skips_mirrors_that_refuse_it() {
        let url = "https://api.github.com/repos/starling-client/starling/releases/latest";
        let got = candidates(url);
        assert_eq!(got.len(), GITHUB_API_MIRRORS.len() + 1);
        assert_eq!(got.last().unwrap(), url);
        assert!(
            got[..GITHUB_API_MIRRORS.len()]
                .iter()
                .all(|u| !u.contains("ghfast.top"))
        );
    }

    #[test]
    fn curseforge_files_use_mcim_and_keep_the_path() {
        for host in ["edge.forgecdn.net", "mediafilez.forgecdn.net"] {
            let url = format!("https://{host}/files/1234/567/mod.jar");
            let got = candidates(&url);
            assert_eq!(got[0], "https://mod.mcimirror.top/files/1234/567/mod.jar");
            assert_eq!(got[1], url);
        }
        let modrinth = "https://cdn.modrinth.com/data/AANobbMI/versions/x/a.jar";
        let got = candidates(modrinth);
        assert_eq!(
            got[0],
            "https://mod.mcimirror.top/data/AANobbMI/versions/x/a.jar"
        );
        assert_eq!(got[1], modrinth);
    }

    #[test]
    fn mojang_hosts_use_bmclapi_paths_then_official() {
        let cases = [
            (
                "https://piston-meta.mojang.com/v1/packages/abc/26.3.json",
                "https://bmclapi2.bangbang93.com/v1/packages/abc/26.3.json",
            ),
            (
                "https://piston-data.mojang.com/v1/objects/abc/client.jar",
                "https://bmclapi2.bangbang93.com/v1/objects/abc/client.jar",
            ),
            (
                "https://libraries.minecraft.net/at/yawk/lz4/1/lz4.jar",
                "https://bmclapi2.bangbang93.com/maven/at/yawk/lz4/1/lz4.jar",
            ),
            (
                "https://resources.download.minecraft.net/ab/abcdef",
                "https://bmclapi2.bangbang93.com/assets/ab/abcdef",
            ),
        ];
        for (url, mirror) in cases {
            let got = candidates(url);
            assert_eq!(got.len(), 2, "{url}");
            assert_eq!(got[0], mirror);
            assert_eq!(got[1], url);
        }
    }

    #[test]
    fn unknown_hosts_only_use_their_official_url() {
        let url = "https://example.com/file.bin";
        assert_eq!(candidates(url), vec![url.to_owned()]);
    }
}
