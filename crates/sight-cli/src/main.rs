//! `sight` — the command line.
//!
//! Small on purpose. The app is the product; this exists so the model can
//! be inspected without a window, and so a CI job can fail a build without
//! a GUI.

mod serve;

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use sight_core::index::Index;
use sight_core::level;
use sight_core::model::Severity;
use sight_core::slice::{self, Request};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() || matches!(args[0].as_str(), "--help" | "-h" | "help") {
        help();
        return;
    }
    // "Which binary do I have?" is the first question after a download, and
    // a version that only appears in the release notes cannot answer it.
    if matches!(args[0].as_str(), "--version" | "-V" | "version") {
        println!("sight {}", env!("CARGO_PKG_VERSION"));
        return;
    }

    let flags = Flags::parse(&args[1..]);
    // A bare word is the bundle path; `--path` is the explicit spelling.
    // Both, because `sight check .` is what a person types and
    // `sight serve --path /repo` is what a script writes.
    // Some verbs spend positionals on their own arguments before the path:
    // `view flow [path]` and `new feature <slug> [path]`. Everything else
    // reads the first positional as the path, which is what a person types.
    let slot = match args[0].as_str() {
        "view" => 1,
        "new" => 2,
        "session" => 2,
        _ => 0,
    };
    // `sight show <id>` reads its argument as a name, not as a folder: the
    // usage line says so, and a person who types a node id should not be
    // told there is no workspace in a folder called `core.load`.
    let mut id: Option<String> = None;
    let root = if args[0] == "show" {
        let mut root = flags.path.clone();
        let mut words: Vec<&String> = Vec::new();
        for arg in &flags.positional {
            if root.is_none() && is_bundle(arg) {
                root = Some(PathBuf::from(arg));
                continue;
            }
            words.push(arg);
        }
        id = words.first().map(|w| (*w).clone());
        root.unwrap_or_else(|| PathBuf::from("."))
    } else {
        flags
            .path
            .clone()
            .or_else(|| flags.positional.get(slot).map(PathBuf::from))
            .unwrap_or_else(|| PathBuf::from("."))
    };

    let result = match args[0].as_str() {
        "check" => check(&root, flags.closure, flags.strict),
        "levels" => levels(&root),
        "view" => view(&root, &flags),
        "nodes" => nodes(&root),
        "show" => show(&root, id.as_deref()),
        "serve" => serve::run(root, flags.port.unwrap_or(7878)),
        "init" => init(&root),
        "app" => app(root),
        "install" => install(&flags),
        "brief" => brief(&root, flags.feature.clone()),
        "new" => new(&root, &flags),
        "session" => session(&root, &flags),
        "spec" => spec(),
        other => {
            eprintln!("unknown command `{other}`\n");
            help();
            std::process::exit(2);
        }
    };

    if let Err(e) = result {
        eprintln!("sight: {e:#}");
        std::process::exit(1);
    }
}

fn help() {
    println!(
        "sight — read a .sight bundle

  sight check [path]              validate, exit 1 on any error
  sight levels [path]             every level and its density
  sight view flow [--level N]     the flow at a level, nested by importance
                [--from ID]       start the story at a node
                [--direction D]   top_down (default) or bottom_up
  sight nodes [path]              every node id, kind, and title
  sight show <id>                 one node, its anchors, and its story
  sight serve [--port 7878]       the same core over HTTP, for the frontend
  sight init [path]               write the smallest bundle that opens
  sight app [path]                open the desktop window on a bundle
  sight brief [--feature ID]      Markdown for a coding agent
  sight new feature <slug>        scaffold a feature folder
  sight install [--print]         put this command on the path
  sight session start <title>     begin a session, pinned to HEAD
  sight session end [id]          close it
  sight session show [id]         the story of how it went
  sight session diff [id]         files changed since the session began
  sight spec                      the agent contract, as an agent reads it
  sight --version                 which build this is

Flags: --level N  --feature ID  --kind KIND  --limit N  --port N  --json  --print  --path PATH
       --actor NAME  --title TEXT  --closure  --strict  --from ID|entry|root
       --direction top_down|bottom_up

  --from      a node id, or `entry`/`root` for the two ends a walk declares
  --direction which end of the story the flow starts from; top_down by default
  --closure   judge the change against the session, not the whole bundle
  --strict    a warning is a failure, for CI and for the agent contract"
    );
}

fn init(root: &Path) -> Result<()> {
    let bundle = sight_core::api::init(root)?;
    println!("wrote {}", bundle.display());
    println!("next: an agent writes nodes/, then `sight check .`");
    Ok(())
}

/// The window is a separate binary. Launching it from here keeps `sight`
/// the one command a person has to remember.
fn app(root: PathBuf) -> Result<()> {
    // `current_exe` reports the path that was typed, not where a symlink
    // points. An installed `sight` lives on the path and links into the app
    // bundle, so without this the window is looked for beside the link — in
    // `~/.local/bin`, where it has never been.
    let exe = std::fs::canonicalize(std::env::current_exe()?)?;
    let dir = exe.parent().unwrap_or(std::path::Path::new("."));
    let candidates = [
        dir.join(window_name()),
        dir.parent().unwrap_or(dir).join(window_name()),
    ];
    // Two people hit this: one builds the app, one installed it. Telling the
    // second to run cargo is advice they cannot take.
    let hint = if exe.components().any(|c| c.as_os_str() == "target") {
        "sight-app is not built; run `cargo build -p sight-app`"
    } else {
        "sight-app is missing beside `sight`; run `sight install` again, or reinstall Sight"
    };
    let bin = candidates.iter().find(|p| p.is_file()).context(hint)?;
    let status = std::process::Command::new(bin)
        .arg(root)
        .status()
        .with_context(|| format!("cannot run {}", bin.display()))?;
    std::process::exit(status.code().unwrap_or(0));
}

/// Sessions: one episode of work, pinned to a commit.
///
/// The whole primitive is four verbs over one folder, because the thing it
/// has to be is cheap enough that an agent starts one without being asked.
fn session(root: &Path, flags: &Flags) -> Result<()> {
    let verb = flags
        .positional
        .first()
        .map(String::as_str)
        .unwrap_or("show");
    // A session id is a folder name, so it never contains a separator and it
    // is never `.`. That is the whole rule for telling an id apart from the
    // bundle path, which shares the same positional slot.
    let id = flags
        .positional
        .get(1)
        .map(String::as_str)
        .filter(|a| !a.contains(std::path::MAIN_SEPARATOR) && *a != ".");
    match verb {
        "start" => {
            let title = flags
                .positional
                .get(1)
                .cloned()
                .or_else(|| flags.title.clone())
                .context("usage: sight session start <title>")?;
            let dir = sight_core::api::session_start(
                root,
                &title,
                flags.feature.as_deref(),
                flags.actor.as_deref(),
            )?;
            println!("{dir}");
            println!("write story.md as you go; `sight session end` when the work stops");
        }
        "end" | "close" => {
            let closed = sight_core::api::session_close(root, id)?;
            println!("closed {closed}");
        }
        "diff" => {
            for file in sight_core::api::session_changed(root, id)? {
                println!("{file}");
            }
        }
        "show" | "list" => {
            let sessions = sight_core::api::sessions(root)?;
            if sessions.is_empty() {
                println!("no sessions");
                return Ok(());
            }
            for s in sessions.iter().filter(|s| id.is_none_or(|w| w == s.id)) {
                println!("{}  {}  [{}]", s.id, s.title, s.status);
                if let Some(base) = &s.base {
                    println!("  from {base}");
                }
                if let Some(story) = &s.story {
                    println!();
                    for line in story.lines() {
                        println!("  {line}");
                    }
                }
            }
        }
        other => anyhow::bail!("`session {other}` is not a verb; try start, end, show, or diff"),
    }
    Ok(())
}

/// Hand a coding agent the shape of the work, not the work.
fn brief(root: &Path, feature: Option<String>) -> Result<()> {
    print!("{}", sight_core::brief::brief(root, feature.as_deref())?);
    Ok(())
}

/// Scaffold the one folder a person cannot write from memory.
fn new(root: &Path, flags: &Flags) -> Result<()> {
    let kind = flags.positional.first().map(String::as_str).unwrap_or("");
    let slug = flags
        .positional
        .get(1)
        .context("usage: sight new feature <slug>")?;
    if kind != "feature" {
        anyhow::bail!("only `sight new feature <slug>` is defined; `{kind}` is not a thing");
    }
    let dir = sight_core::api::new_feature(root, slug, flags.kind.as_deref())?;
    println!("{}", dir.display());
    Ok(())
}

/// Put this executable on the path, or report where it already is.
///
/// The desktop app calls the same code, so "activate the command line"
/// means one symlink whichever front you started from.
fn install(flags: &Flags) -> Result<()> {
    let dir = flags
        .positional
        .first()
        .map(PathBuf::from)
        .unwrap_or_else(sight_core::install::default_dir);

    let status = if flags.print {
        sight_core::install::status(&dir)
    } else {
        let source = std::env::current_exe()?;
        sight_core::install::install(&source, &dir)?
    };

    // Three questions, three lines: is it in this folder, is the window
    // beside it, and does typing `sight` reach it.
    if Path::new(&status.target).is_file() {
        println!("sight is at {}", status.target);
    } else {
        println!("nothing is installed at {}", status.target);
    }
    match &status.window {
        Some(path) => println!("sight-app is beside it at {path}"),
        None => println!("sight-app is not there; `sight app` will not find the window"),
    }
    match &status.found {
        Some(path) if *path != status.target => println!("typing `sight` runs {path} instead"),
        Some(_) => {}
        None => println!("typing `sight` finds nothing yet"),
    }
    if !status.target_on_path {
        println!(
            "{} is not searched by your shell. Add this line:",
            status.target
        );
        println!("\n  {}\n", status.path_line);
    } else {
        println!("{} is searched by your shell.", status.target);
    }
    Ok(())
}

fn check(root: &Path, closure: bool, strict: bool) -> Result<()> {
    let ws = sight_core::open(root)?;
    let domains = ws.nodes.iter().filter(|n| n.depth == 1).count();

    // What the session changed is a git question. A map that leaves half the
    // change out is not wrong, it is incomplete, and incompleteness is the
    // thing a reader cannot see for themselves.
    //
    // It is opt-in because it judges a diff, not a bundle: run against a
    // working tree in the middle of a change it reports every file that was
    // touched and not yet described, which is the normal state of a
    // repository rather than a fault in it.
    let mut diagnostics = ws.diagnostics.clone();
    if let Some(session) = ws.active_session().filter(|_| closure) {
        if let (Some(base), Some(feature)) = (session.base.clone(), session.feature.clone()) {
            match sight_core::api::session_changed(&ws.repo, Some(&session.id)) {
                Ok(changed) => {
                    diagnostics.extend(sight_core::check::untold(&ws, &feature, &changed));
                }
                Err(e) => eprintln!("note: no closure check against {base}: {e}"),
            }
        }
    }

    let errors = diagnostics
        .iter()
        .filter(|d| d.severity == Severity::Error)
        .count();
    let warnings = diagnostics
        .iter()
        .filter(|d| d.severity == Severity::Warning)
        .count();

    println!(
        "nodes={} domains={} features={} errors={} warnings={}",
        ws.nodes.len(),
        domains,
        ws.features.len(),
        errors,
        warnings
    );
    for d in &diagnostics {
        let mark = match d.severity {
            Severity::Error => "E",
            Severity::Warning => "W",
            Severity::Info => "I",
        };
        let file = d
            .file
            .as_ref()
            .map(|f| shorten(f, &ws.repo))
            .unwrap_or_default();
        println!("  {mark} {file}: {} [{}]", d.message, d.code);
    }
    // `--strict` is the gate a CI job and the agent contract both mean: a
    // warning is a thing nobody is going to fix, so it fails here.
    if errors > 0 || (strict && warnings > 0) {
        std::process::exit(1);
    }
    Ok(())
}

/// A path in a report is relative to the repository. An absolute path is noise
/// in a terminal, it differs between two machines reading the same bundle, and
/// it does not survive being pasted into a review.
fn shorten(path: &Path, repo: &Path) -> String {
    path.strip_prefix(repo)
        .unwrap_or(path)
        .display()
        .to_string()
}

/// The agent contract, printed from the file rather than restated, so the
/// binary and the document cannot drift apart.
/// Whether a word names a folder that holds a bundle.
fn is_bundle(dir: &str) -> bool {
    let path = Path::new(dir);
    path.join("workspace.toml").is_file() || path.join(".sight/workspace.toml").is_file()
}

fn window_name() -> &'static str {
    if cfg!(windows) {
        "sight-app.exe"
    } else {
        "sight-app"
    }
}

fn spec() -> Result<()> {
    print!("{}", include_str!("../../../docs/agent-spec.md"));
    Ok(())
}

fn levels(root: &Path) -> Result<()> {
    let ws = sight_core::open(root)?;
    let index = Index::build(&ws);
    println!("level  nodes  edges  degree  hub  default");
    for row in level::report(&index) {
        println!(
            "{:>5}  {:>5}  {:>5}  {:>6.2}  {:>3}  {}",
            row.level,
            row.density.nodes,
            row.density.edges,
            row.density.degree,
            row.density.max_degree,
            if row.is_default { "<-" } else { "" }
        );
    }
    Ok(())
}

fn view(root: &Path, flags: &Flags) -> Result<()> {
    let ws = sight_core::open(root)?;
    let index = Index::build(&ws);
    let level = flags.level.unwrap_or_else(|| level::default_level(&index));

    let feature = flags
        .feature
        .as_deref()
        .and_then(|id| ws.feature(id))
        .or_else(|| ws.features.first());

    // Which end of the story: the flag, else the reading's own flow view,
    // else the reader arrives from outside. Same order the window uses, so
    // the terminal and the picture never disagree about what they show.
    let direction = flags
        .direction
        .as_deref()
        .and_then(sight_core::layout::Direction::parse)
        .or_else(|| {
            feature
                .and_then(|f| f.views.iter().find(|v| v.ty == "flow"))
                .and_then(|v| v.options.get("direction"))
                .and_then(|v| v.as_str())
                .and_then(sight_core::layout::Direction::parse)
        })
        .unwrap_or_default();

    // `--from entry` and `--from root` are the names the bundle declares,
    // so a caller does not have to know the id to ask the same question the
    // window asks. Anything else is taken as a node id.
    let walk = feature
        .map(|f| &f.walk)
        .filter(|w| !w.is_empty())
        .unwrap_or(&ws.walk);
    let from = match flags.from.as_deref() {
        Some("entry") => walk.entry.clone(),
        Some("root") => walk.root.clone(),
        Some(other) => Some(other.to_string()),
        None => match direction {
            sight_core::layout::Direction::TopDown => walk.entry.clone(),
            sight_core::layout::Direction::BottomUp => walk.root.clone(),
        },
    };
    if flags.from.is_some() && from.is_none() {
        anyhow::bail!(
            "this bundle declares no walk; write `[walk] entry = \"...\"` in workspace.toml"
        );
    }

    let req = Request {
        level,
        limit: flags.limit.unwrap_or(5_000),
        map: feature.and_then(|f| f.map.as_ref()),
        layout: feature.map(|f| &f.layout),
        from: from.as_deref(),
        direction,
        ..Request::default()
    };
    let slice = slice::build(&index, &req);

    if flags.json {
        println!("{}", serde_json::to_string(&slice)?);
    } else {
        println!(
            "flow  level {}  {} nodes  {} edges  degree {:.2}{}",
            slice.level,
            slice.nodes.len(),
            slice.edges.len(),
            slice.density.degree,
            if slice.truncated {
                format!("  ({} of {})", slice.nodes.len(), slice.total)
            } else {
                String::new()
            }
        );
        println!("reading {}", slice.direction.replace('_', "-"));
        if let Some(origin) = &slice.origin {
            println!("story starts at {origin}");
        }
        // The picture is nesting, so the list is indentation: a box sits one
        // step in from the box that needed it, and a box the flow never
        // reaches sits at the margin under a line.
        let by_id: std::collections::HashMap<&str, &sight_core::slice::SliceNode> =
            slice.nodes.iter().map(|n| (n.id.as_str(), n)).collect();
        let mut kids: std::collections::HashMap<&str, Vec<&sight_core::slice::SliceNode>> =
            std::collections::HashMap::new();
        let mut roots = Vec::new();
        for n in &slice.nodes {
            match by_id.get(n.inside.as_str()) {
                Some(&parent) => kids.entry(parent.id.as_str()).or_default().push(n),
                None => roots.push(n),
            }
        }
        for list in kids.values_mut() {
            list.sort_by(|a, b| a.x.total_cmp(&b.x));
        }
        roots.sort_by(|a, b| {
            a.distance
                .unwrap_or(u32::MAX)
                .cmp(&b.distance.unwrap_or(u32::MAX))
                .then(a.x.total_cmp(&b.x))
        });
        fn show(
            node: &sight_core::slice::SliceNode,
            step: usize,
            kids: &std::collections::HashMap<&str, Vec<&sight_core::slice::SliceNode>>,
        ) {
            let indent = if node.distance.is_some() {
                "  ".repeat(step + 1)
            } else {
                "    ".to_string()
            };
            let via = if node.via.is_empty() {
                String::new()
            } else {
                format!("{:<12}", node.via)
            };
            println!(
                "{indent}{via}{:<10} {:<28} {:<9} {}",
                node.kind, node.id, node.state, node.title
            );
            if let Some(list) = kids.get(node.id.as_str()) {
                for kid in list {
                    show(kid, step + 1, kids);
                }
            }
        }
        let mut apart = false;
        for node in &roots {
            if node.distance.is_none() && !apart {
                println!("  not in this flow");
                apart = true;
            }
            show(node, 0, &kids);
        }
    }
    Ok(())
}

fn nodes(root: &Path) -> Result<()> {
    let ws = sight_core::open(root)?;
    for node in &ws.nodes {
        println!("{:<9} {:<32} {}", node.kind, node.id, node.title);
    }
    Ok(())
}

fn show(root: &Path, id: Option<&str>) -> Result<()> {
    let id = id.context("sight show <id>")?;
    let ws = sight_core::open(root)?;
    let node = ws.node(id).with_context(|| format!("no node `{id}`"))?;

    println!("{}  ({})", node.title, node.kind);
    println!("{}", node.id);
    if !node.summary.is_empty() {
        println!("\n{}", node.summary);
    }
    for anchor in &node.anchors {
        println!(
            "\nanchor  {}{}{}",
            anchor.path.display(),
            anchor
                .symbol
                .as_ref()
                .map(|s| format!("#{s}"))
                .unwrap_or_default(),
            if anchor.planned { "  (planned)" } else { "" }
        );
    }
    let story = ws.root.join(&node.dir).join("story.md");
    if let Ok(text) = std::fs::read_to_string(&story) {
        println!("\n{text}");
    }
    Ok(())
}

#[derive(Default)]
struct Flags {
    path: Option<PathBuf>,
    level: Option<u8>,
    limit: Option<usize>,
    feature: Option<String>,
    json: bool,
    port: Option<u16>,
    /// Report where the command is instead of writing a link.
    print: bool,
    /// Compare the bundle against what the session changed.
    closure: bool,
    /// Fail on warnings, the way CI and the agent contract mean.
    strict: bool,
    /// The feature kind for `sight new`, e.g. `bug`.
    kind: Option<String>,
    /// Who is working, for `sight session start`.
    actor: Option<String>,
    /// The title, when a positional would be awkward.
    title: Option<String>,
    /// The node a flow starts from. `--from entry` and `--from root` mean
    /// the two ends the bundle's walk declares.
    from: Option<String>,
    /// Which end of the story to read from: `top_down` (default) or
    /// `bottom_up`.
    direction: Option<String>,
    positional: Vec<String>,
}

impl Flags {
    fn parse(args: &[String]) -> Flags {
        let mut f = Flags::default();
        let mut i = 0;
        while i < args.len() {
            let arg = args[i].as_str();
            // `--key value` and `--key=value` are both accepted, because a
            // shell alias and a CI file should not need different syntax.
            let (key, inline) = match arg.split_once('=') {
                Some((k, v)) if k.starts_with("--") => (k, Some(v.to_string())),
                _ => (arg, None),
            };
            let mut value = || -> Option<String> {
                match inline.clone() {
                    Some(v) => Some(v),
                    None => {
                        if arg.starts_with("--") {
                            i += 1;
                            args.get(i).cloned()
                        } else {
                            None
                        }
                    }
                }
            };
            match key {
                "--path" => f.path = value().map(PathBuf::from),
                "--level" => f.level = value().and_then(|v| v.parse().ok()),
                "--limit" => f.limit = value().and_then(|v| v.parse().ok()),
                "--feature" => f.feature = value(),
                "--json" => f.json = true,
                "--port" => f.port = value().and_then(|v| v.parse().ok()),
                "--print" => f.print = true,
                "--closure" => f.closure = true,
                "--strict" => f.strict = true,
                "--kind" => f.kind = value(),
                "--actor" => f.actor = value(),
                "--title" => f.title = value(),
                "--from" => f.from = value(),
                "--direction" => f.direction = value(),
                _ if !arg.starts_with("--") => f.positional.push(arg.to_string()),
                // A flag nobody reads is worse than a flag that fails: it
                // looks like it did something. `sight check --strict` was
                // green on warnings for exactly this reason.
                other => {
                    eprintln!("unknown flag `{other}`\n");
                    help();
                    std::process::exit(2);
                }
            }
            i += 1;
        }
        f
    }
}
