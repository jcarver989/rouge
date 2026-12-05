mod pages;

use crate::error::{Result, ensure, invalid};
use crate::packager::{Build, need};
use crate::platform::Platform;
use crate::workflow::{self, CHECKOUT, Ci, PUBLISHING, ci_options};
use crate::{Channel, RougePublish, Target, secrets};
use cargo_metadata::MetadataCommand;
use framer::github::{Job, Step};
use framer::yaml::Yaml;
use std::ffi::OsStr;
use std::fmt::Write;
use std::fs;
use std::path::{Path, PathBuf};
use std::{env, iter};
use xshell::cmd;

const TRIPLE: &str = "wasm32-unknown-unknown";
const PROFILE: &str = "wasm-release";
const PROFILE_CONFIG: &str = include_str!("profile.toml");
const MODULES: [(&str, Option<&str>); 2] = [("app", None), ("app_gl", Some("rouge/webgl"))];
const PRELOADED: [&str; 2] = ["inter", "lilex"];
const PAGE_URL: &str = "${{ steps.deployment.outputs.page_url }}";
const PAGES_ARTIFACT: &str =
    "actions/upload-pages-artifact@7b1f4a764d45c48632c6b24a0339c27f5614fb0b";
const PAGES_DEPLOY: &str = "actions/deploy-pages@d6db90164ac5ed86f2b6aed7e0febac5b3c0c03e";
const POSTPROCESS: &str = include_str!("postprocess.sh");

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct GitHubPages;

#[derive(Clone, Debug)]
pub struct Web {
    ci: Ci,
    max_wasm_bytes: Option<u64>,
    max_brotli_bytes: Option<u64>,
}

impl Web {
    pub fn new(_destination: GitHubPages) -> Self {
        Self {
            ci: Ci::default(),
            max_wasm_bytes: None,
            max_brotli_bytes: None,
        }
    }

    pub fn max_wasm_bytes(mut self, bytes: u64) -> Self {
        self.max_wasm_bytes = Some(bytes);
        self
    }

    pub fn max_brotli_bytes(mut self, bytes: u64) -> Self {
        self.max_brotli_bytes = Some(bytes);
        self
    }
}

impl From<GitHubPages> for Web {
    fn from(destination: GitHubPages) -> Self {
        Self::new(destination)
    }
}

ci_options!(Web);

impl Platform for Web {
    fn target(&self) -> Target {
        Target::Web
    }

    fn validate(&self, _config: &RougePublish) -> Result<(), String> {
        if self.max_wasm_bytes == Some(0) {
            return Err("web max_wasm_bytes must be greater than zero".into());
        }
        if self.max_brotli_bytes == Some(0) {
            return Err("web max_brotli_bytes must be greater than zero".into());
        }
        Ok(())
    }

    fn job(&self, _config: &RougePublish) -> Job {
        let target = self.target();
        let checkout = Step::uses(CHECKOUT).with("persist-credentials", PUBLISHING);
        self.ci
            .job(target, "ubuntu-24.04", 45, checkout)
            .permission("contents", "write")
            .permission("pages", "write")
            .permission("id-token", "write")
            .step(
                workflow::rouge("Check Pages setup", "doctor", target)
                    .condition(PUBLISHING)
                    .env("GH_TOKEN", "${{ github.token }}"),
            )
            .step(
                Step::run("sudo apt-get update && sudo apt-get install -y binaryen brotli")
                    .name("Install web build tools"),
            )
            .step(workflow::binstall())
            .step(workflow::rouge("Build web package", "build", target))
            .step(workflow::inspect(target, "*"))
            .step(workflow::rouge("Stage Pages channel", "stage", target).condition(PUBLISHING))
            .step(
                Step::uses(PAGES_ARTIFACT)
                    .name("Stage Pages deployment")
                    .condition(PUBLISHING)
                    .with("path", ".rouge/out/pages"),
            )
            .step(
                Step::uses(PAGES_DEPLOY)
                    .name("Deploy Pages")
                    .id("deployment")
                    .condition(PUBLISHING),
            )
            .step(
                workflow::rouge("Record deployed Pages channel", "publish", target)
                    .condition(PUBLISHING),
            )
            .step(
                workflow::rouge("Print website link", "link", target)
                    .condition(PUBLISHING)
                    .env("SITE_URL", PAGE_URL),
            )
    }

    fn environment(&self) -> Yaml {
        Yaml::map()
            .with(
                "name",
                "${{ inputs.channel == 'check' && 'rouge-package-check' || 'github-pages' }}",
            )
            .with("url", PAGE_URL)
    }

    fn doctor(&self, build: &Build) -> Result<()> {
        if !build.publishing() {
            return Ok(());
        }
        let sh = &build.sh;
        let repository = env::var("GITHUB_REPOSITORY").unwrap_or_else(|_| "{owner}/{repo}".into());
        let source = cmd!(sh, "gh api repos/{repository}/pages --jq .build_type")
            .ignore_stderr()
            .read();
        ensure(
            source.is_ok_and(|source| source == "workflow"),
            "Set Settings → Pages → Build and deployment → Source to GitHub Actions.",
        )
    }

    fn build(&self, build: &Build) -> Result<()> {
        let bindgen = resolve_bindgen(build)?;
        need("wasm-opt")?;
        let sh = &build.sh;
        build
            .isolated(cmd!(sh, "rustup target add {TRIPLE}"))
            .run()?;
        let config = build.root.join(format!(".rouge/out/tools/{PROFILE}.toml"));
        sh.write_file(&config, PROFILE_CONFIG)?;
        for (module, feature) in MODULES {
            let wasm = compile_wasm(build, &config, feature)?;
            generate_bindings(build, &bindgen, &wasm, module)?;
        }
        let preloads = copy_fonts(build)?;
        write_site(build, &preloads)?;
        if self.max_brotli_bytes.is_some() {
            need("brotli")?;
        }
        let out = &build.out;
        for (module, _) in MODULES {
            build
                .isolated(cmd!(sh, "sh -c {POSTPROCESS} postprocess {out} {module}"))
                .run()?;
        }
        for (module, _) in MODULES {
            for (asset, limit, required) in [
                (format!("{module}_bg.wasm"), self.max_wasm_bytes, true),
                (
                    format!("{module}_bg.wasm.br"),
                    self.max_brotli_bytes,
                    self.max_brotli_bytes.is_some(),
                ),
            ] {
                let path = out.join(&asset);
                if !required && !path.try_exists()? {
                    continue;
                }
                let bytes = fs::metadata(path)?.len();
                build.summarize(&format!("Web bundle: `{asset}` {bytes} bytes"))?;
                if let Some(limit) = limit
                    && bytes > limit
                {
                    return invalid(format!(
                        "{asset} is {bytes} bytes, exceeding its {limit} byte budget"
                    ));
                }
            }
        }
        Ok(())
    }

    fn stage(&self, build: &Build) -> Result<()> {
        pages::stage(build)
    }

    fn publish(&self, build: &Build) -> Result<()> {
        pages::publish(build)
    }

    fn link(&self, build: &Build) -> Result<()> {
        let Ok(site) = env::var("SITE_URL") else {
            return invalid("Set SITE_URL to the deployed Pages URL");
        };
        let site = site.trim_end_matches('/');
        let path = if build.channel == Channel::Preview {
            "preview/"
        } else {
            ""
        };
        build.summarize(&format!("[Open the web app]({site}/{path})"))
    }
}

fn resolve_bindgen(build: &Build) -> Result<PathBuf> {
    let (sh, app) = (&build.sh, &build.app);
    let lock = sh.read_file(&app.lock)?;
    let lines: Vec<&str> = lock.lines().collect();
    let mut versions = lines
        .windows(2)
        .filter(|pair| pair[0] == "name = \"wasm-bindgen\"")
        .filter_map(|pair| pair[1].strip_prefix("version = \"")?.strip_suffix('"'));
    let (Some(version), None) = (versions.next(), versions.next()) else {
        return invalid("Expected exactly one wasm-bindgen version in Cargo.lock");
    };
    build.tool("wasm-bindgen", "wasm-bindgen-cli", version, &[])
}

fn compile_wasm(build: &Build, config: &Path, feature: Option<&str>) -> Result<PathBuf> {
    let features = feature
        .into_iter()
        .flat_map(|feature| [OsStr::new("--features"), OsStr::new(feature)]);
    let options: Vec<&OsStr> = iter::once(OsStr::new("--config"))
        .chain(iter::once(config.as_os_str()))
        .chain(features)
        .collect();
    Ok(build
        .compile(TRIPLE, PROFILE, &options)?
        .join(format!("{}.wasm", build.app.target)))
}

fn generate_bindings(build: &Build, bindgen: &Path, wasm: &Path, module: &str) -> Result<()> {
    let (sh, out) = (&build.sh, &build.out);
    cmd!(
        sh,
        "{bindgen} --target web --no-typescript --remove-name-section --remove-producers-section --out-name {module} --out-dir {out} {wasm}"
    )
    .run()?;
    Ok(())
}

fn copy_fonts(build: &Build) -> Result<Vec<String>> {
    let mut command = MetadataCommand::new();
    command.current_dir(&build.root).other_options([
        "--locked".to_owned(),
        "--offline".to_owned(),
        "--filter-platform".to_owned(),
        TRIPLE.to_owned(),
    ]);
    for secret in secrets::all() {
        command.env_remove(secret);
    }
    let metadata = command.exec()?;
    let widgets: Vec<_> = metadata
        .packages
        .iter()
        .filter(|package| package.name.as_str() == "rouge-widgets")
        .collect();
    let fonts = match widgets.as_slice() {
        [] => return Ok(Vec::new()),
        [widgets] => widgets.manifest_path.with_file_name("assets/fonts"),
        _ => return invalid("Expected one rouge-widgets version in the app's dependencies"),
    };
    let (sh, target) = (&build.sh, build.out.join("fonts"));
    sh.create_dir(&target)?;
    cmd!(sh, "cp -R {fonts}/. {target}").run()?;
    let mut preloads = Vec::new();
    for family in PRELOADED {
        for file in sh.read_dir(target.join(family)).unwrap_or_default() {
            if file.extension() == Some(OsStr::new("ttf"))
                && let Ok(relative) = file.strip_prefix(&build.out)
            {
                preloads.push(relative.to_string_lossy().into_owned());
            }
        }
    }
    preloads.sort();
    Ok(preloads)
}

fn write_site(build: &Build, preloads: &[String]) -> Result<()> {
    let (sh, app, out) = (&build.sh, &build.app, &build.out);
    let name = app
        .name
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('"', "&quot;");
    let mut link = "";
    if let Some(icon) = &app.icon {
        build.copy(icon, out.join("icon.png"))?;
        link = "\n  <link rel=\"icon\" href=\"./icon.png\">";
    }
    let mut fonts = String::new();
    for font in preloads {
        let _ = write!(
            fonts,
            "\n  <link rel=\"preload\" href=\"./{font}\" as=\"fetch\" crossorigin>"
        );
    }
    let page = include_str!("index.html")
        .replace("@@NAME@@", &name)
        .replace("@@ICON@@", link)
        .replace("@@FONTS@@", &fonts);
    Ok(sh.write_file(out.join("index.html"), page)?)
}
