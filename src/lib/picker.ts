/**
 * Choosing a folder.
 *
 * The desktop window asks the OS; a browser tab cannot, so it offers the
 * path of whatever `sight serve` was started on and nothing else. Both
 * return a path or null, which keeps the caller free of the difference.
 */

import { inTauri } from "./bridge";

export async function pickFolder(title = "Open a repository"): Promise<string | null> {
  if (!inTauri) return null;
  const { open } = await import("@tauri-apps/plugin-dialog");
  const picked = await open({ directory: true, multiple: false, title });
  return typeof picked === "string" ? picked : null;
}

/** The last path segment, for a title bar that has no room for a path. */
export function folderName(path: string): string {
  const parts = path.split(/[\\/]/).filter(Boolean);
  return parts[parts.length - 1] ?? path;
}
