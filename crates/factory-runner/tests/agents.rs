use std::fs;
use std::path::{Path, PathBuf};

use factory_core::{Agent, Task};
use factory_runner::{Expect, prompt};
use serde_json::{Value, json};

/// The repository root, two levels up from this crate's directory.
fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("the crate sits under crates/<name>")
        .to_path_buf()
}

fn agents_dir() -> PathBuf {
    repo_root().join("agents")
}

#[test]
fn the_directory_ships_the_skills_and_schemas() {
    let agents = agents_dir();
    for file in [
        ".claude-plugin/plugin.json",
        "skills/review/SKILL.md",
        "skills/comment-review/SKILL.md",
        "skills/unslop/SKILL.md",
        "schemas/review.json",
        "schemas/quick-review.json",
        "README.md",
    ] {
        assert!(agents.join(file).is_file(), "agents is missing {file}");
    }
}

#[test]
fn the_unslop_skill_is_a_regular_file() {
    let meta = fs::symlink_metadata(agents_dir().join("skills/unslop/SKILL.md")).unwrap();
    assert!(
        meta.file_type().is_file(),
        "the image COPY and the agents mount do not follow a symlink that leaves agents/"
    );
}

#[test]
fn the_manifest_names_the_factory_plugin() {
    let text = fs::read_to_string(agents_dir().join(".claude-plugin/plugin.json")).unwrap();
    let manifest: Value = serde_json::from_str(&text).expect("plugin.json parses");
    assert_eq!(manifest["name"], "factory");
}

#[test]
fn each_skill_declares_its_name() {
    for name in ["review", "comment-review", "unslop"] {
        let skill =
            fs::read_to_string(agents_dir().join("skills").join(name).join("SKILL.md")).unwrap();
        assert!(
            skill.contains(&format!("name: {name}")),
            "the {name} skill does not name itself"
        );
    }
}

#[test]
fn no_bundled_skill_names_claude_md_as_the_only_rules_file() {
    // unslop is left out: it names CLAUDE.md as a file to write, not the rules file to read.
    for name in ["review", "comment-review"] {
        let skill =
            fs::read_to_string(agents_dir().join("skills").join(name).join("SKILL.md")).unwrap();
        if skill.contains("CLAUDE.md") {
            assert!(
                skill.contains("AGENTS.md"),
                "the {name} skill names CLAUDE.md without AGENTS.md, so a Codex run reads the \
                 wrong rules file"
            );
        }
    }
}

#[test]
fn the_review_schema_parses_and_offers_approve_or_changes() {
    let text = fs::read_to_string(agents_dir().join("schemas/review.json")).unwrap();
    let schema: Value = serde_json::from_str(&text).expect("the review schema parses");
    let outcomes = schema["properties"]["outcome"]["enum"]
        .as_array()
        .expect("the outcome has an enum");
    assert!(outcomes.contains(&json!("approve")));
    assert!(outcomes.contains(&json!("changes")));
    assert!(
        schema["properties"]["feedback"].is_object(),
        "a changes verdict carries feedback"
    );
    assert_eq!(schema["required"], json!(["outcome"]));
}

#[test]
fn the_worker_image_bundles_the_agents_directory() {
    let containerfile =
        fs::read_to_string(repo_root().join("containers/worker/Containerfile")).unwrap();
    assert!(
        containerfile.contains("COPY") && containerfile.contains("agents"),
        "the worker Containerfile does not copy the agents directory into the image"
    );
    let install = fs::read_to_string(repo_root().join("deploy/install.sh")).unwrap();
    assert!(
        install.contains("containers/worker/Containerfile"),
        "install.sh must build the worker from the repository root so the COPY sees agents/"
    );
}

#[test]
fn the_review_prompt_lets_the_agent_use_repository_skills() {
    let text = prompt(&Task::Review, Expect::Commits, Agent::Claude);
    assert!(text.contains("\"approve\""));
    assert!(text.contains("\"changes\""));
    assert!(
        text.to_lowercase().contains("skill"),
        "the review prompt does not mention the repository's skills"
    );
}
