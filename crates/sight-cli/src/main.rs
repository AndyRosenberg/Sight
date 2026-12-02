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
    if args.is_empty() || args[0] == "--help" || args[0] == "-h" {
        help();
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
    let root = flags
        .path
        .clone()
        .or_else(|| flags.positional.get(slot).map(PathBuf::from))
        .unwrap_or_else(|| PathBuf::from("."));

    let result = match args[0].as_str() {
        "check" => check(&root, flags.closure),
        "levels" => levels(&root),
        "view" => view(&root, &flags),
        "nodes" => nodes(&root),
        "show" => show(&root, &flags),
        "serve" => serve::run(root, flags.port.unwrap_or(7878)),
        "init" => init(&root),
        "app" => app(root),
        "install" => install(&flags),
        "brief" => brief(&root, flags.feature.clone()),
        "new" => new(&root, &flags),
        "session" => session(&root, &flags),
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
  sight view flow [--level N]     the flow at a level, as JSON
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

Flags: --level N  --feature ID  --kind KIND  --limit N  --port N  --json  --print  --path PATH
       --actor NAME  --title TEXT"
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
    let exe = std::env::current_exe()?;
    let dir = exe.parent().unwrap_or(std::path::Path::new("."));
    let candidates = [
        dir.join("sight-app"),
        dir.parent().unwrap_or(dir).join("sight-app"),
    ];
    let bin = candidates
        .iter()
        .find(|p| p.is_file())
        .context("sight-app is not built; run `cargo build`")?;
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
        sight_core::install::status()
    } else {
        let source = std::env::current_exe()?;
        sight_core::install::install(&source, &dir)?
    };

    match &status.found {
        Some(path) => println!("sight is on the path at {path}"),
        None => println!("sight is not on the path"),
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

fn check(root: &Path, closure: bool) -> Result<()> {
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
            .map(|f| f.display().to_string())
            .unwrap_or_default();
        println!("  {mark} {file}: {} [{}]", d.message, d.code);
    }
    if errors > 0 {
        std::process::exit(1);
    }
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

    let req = Request {
        level,
        limit: flags.limit.unwrap_or(5_000),
        map: feature.and_then(|f| f.map.as_ref()),
        layout: feature.map(|f| &f.layout),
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
        for n in &slice.nodes {
            println!(
                "  {:<10} {:<28} {:<9} {}{}",
                n.kind,
                n.id,
                n.state,
                n.title,
                if n.children > 0 {
                    format!("  +{}", n.children)
                } else {
                    String::new()
                }
            );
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

fn show(root: &Path, flags: &Flags) -> Result<()> {
    let id = flags.positional.first().context("sight show <id>")?.clone();
    let ws = sight_core::open(root)?;
    let node = ws.node(&id).with_context(|| format!("no node `{id}`"))?;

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
    /// The feature kind for `sight new`, e.g. `bug`.
    kind: Option<String>,
    /// Who is working, for `sight session start`.
    actor: Option<String>,
    /// The title, when a positional would be awkward.
    title: Option<String>,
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
                "--kind" => f.kind = value(),
                "--actor" => f.actor = value(),
                "--title" => f.title = value(),
                _ if !arg.starts_with("--") => f.positional.push(arg.to_string()),
                _ => {}
            }
            i += 1;
        }
        f
    }
}
