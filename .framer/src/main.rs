use framer::Project;
use framer::github::{self, Step};
use framer::rust::CargoWorkspace;
use framer::toml_edit::Array;
use framer_presets::{
    Ci, CompilingJob, Dist, Release, ReleasePlz, Rust, RustMonorepo, Tools, Workspace,
};
use std::mem;
use std::process::ExitCode;

const ALLOWED_PEDANTIC_LINTS: [&str; 8] = [
    "cast_possible_truncation",
    "cast_precision_loss",
    "cast_sign_loss",
    "float_cmp",
    "needless_pass_by_value",
    "too_many_lines",
    "unnecessary_wraps",
    "unreadable_literal",
];

const SYSTEM_LIBRARIES: [&str; 2] = ["libfontconfig-dev", "libwebkit2gtk-4.1-dev"];

const TEST_ON_LINUX: &str = "github.job == 'test' && runner.os == 'Linux'";

const ONE_RUN_PER_PULL_REQUEST: &str =
    "${{ github.workflow }}-${{ github.event_name == 'pull_request' && github.ref || github.sha }}";

fn main() -> ExitCode {
    let mut project = Project::new();
    project.apply(
        RustMonorepo::new()
            .rust(Rust::new("1.100").targets([
                "aarch64-apple-ios",
                "aarch64-apple-ios-sim",
                "aarch64-linux-android",
            ]))
            .workspace(
                Workspace::new()
                    .license("MIT")
                    .members(["crates/*", "crates/rouge-framer/tests/fixtures/mobile"]),
            )
            .tools(Tools::new().mise_toml())
            .ci(Ci::new()
                .apt_packages(SYSTEM_LIBRARIES)
                .setup(
                    Step::run("sudo apt-get install -y libvulkan1 mesa-vulkan-drivers")
                        .name("Install Vulkan software rendering")
                        .condition(TEST_ON_LINUX),
                )
                .setup(
                    Step::run(
                        "sudo apt-get install -y xvfb && (Xvfb :99 -screen 0 1280x1024x24 &) && echo \"DISPLAY=:99\" >> \"$GITHUB_ENV\"",
                    )
                    .name("Start a virtual X display")
                    .condition(TEST_ON_LINUX),
                )
                .compiling_job(
                    CompilingJob::new("lint", "Clippy and docs", "lint")
                        .step(Step::run("mise run doc-check").condition("!cancelled()")),
                ))
            .release(
                Release::new()
                    .release_plz(
                        ReleasePlz::new()
                            .publish_to_crates_io()
                            .set("semver_check", true)
                            .apt_packages(SYSTEM_LIBRARIES),
                    )
                    .dist(
                        Dist::new()
                            .set("tag-namespace", "rouge-cli")
                            .set("precise-builds", true),
                    ),
            )
            .without_conventions(),
    );
    if let Some(workspace) = project.get_mut::<CargoWorkspace>() {
        let lints = workspace.lints_mut();
        *lints = mem::take(lints).allow_clippy(ALLOWED_PEDANTIC_LINTS);
    }
    if let Some(ci) = project.get_mut::<github::Ci>() {
        shorten_ci(ci);
    }
    project
        .toml("mise.toml")
        .set(
            "tasks.fmt.description",
            "Format all code, including modules declared inside cfg_select!",
        )
        .set(
            "tasks.fmt.run",
            Array::from_iter(["cargo fmt --all".to_owned(), rustfmt_every_file("")]),
        )
        .set(
            "tasks.fmt-check.description",
            "Check formatting, including modules declared inside cfg_select!",
        )
        .set(
            "tasks.fmt-check.run",
            Array::from_iter([
                "cargo fmt --all -- --check".to_owned(),
                rustfmt_every_file(" --check"),
            ]),
        )
        .set(
            "tasks.test-ci.description",
            "Run tests with nextest's CI profile, which writes JUnit results, against dependencies built with the ci Cargo profile",
        )
        .set("tasks.test-ci.depends", Array::new())
        .set(
            "tasks.test-ci.run",
            Array::from_iter([
                r#""$(mise which cargo-nextest)" nextest run --locked --profile ci --cargo-profile ci --workspace --all-features --no-tests pass"#,
                "cargo test --locked --profile ci --doc --workspace --all-features",
                "cargo test --locked --profile ci -p rouge-syntax --no-default-features --test integration features_test::",
                "cargo test --locked --profile ci -p rouge-syntax --no-default-features --features lang-rust --test integration features_test::",
                "cargo test --locked --profile ci -p rouge-syntax --no-default-features --features lang-sql --test integration features_test::",
            ]),
        );
    project.synth()
}

fn rustfmt_every_file(arguments: &str) -> String {
    format!(
        "find .framer crates -name target -prune -o -name '*.rs' -print0 | xargs -0 rustfmt{arguments}"
    )
}

fn shorten_ci(ci: &mut github::Ci) {
    let workflow = ci.workflow_mut();
    *workflow = workflow.clone().concurrency(ONE_RUN_PER_PULL_REQUEST, true);
    workflow.remove_job("docs");
}
