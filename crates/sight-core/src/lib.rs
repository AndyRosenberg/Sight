//! Sight's model, index, coarsening, slicing, and check.

pub mod anchor;
pub mod api;
pub mod brief;
pub mod check;
pub mod index;
pub mod install;
pub mod layout;
pub mod level;
pub mod live;
pub mod load;
pub mod model;
pub mod slice;
pub mod time;

pub use model::*;

/// Convenience: load a bundle and check it in one call.
pub fn open(root: impl AsRef<std::path::Path>) -> anyhow::Result<model::Workspace> {
    let loaded = load::load(root)?;
    let mut workspace = loaded.workspace;
    let mut diags = check::check(&workspace);
    workspace.diagnostics.append(&mut diags);
    for failure in &loaded.failures {
        workspace.diagnostics.push(model::Diagnostic::error(
            "bundle.parse",
            Some(failure.file.clone()),
            failure.message.clone(),
        ));
    }
    Ok(workspace)
}
