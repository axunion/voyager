import { createStore } from "solid-js/store";
import { type Entry, listRoots, readDirectory } from "../lib/ipc";
import { explorer } from "./explorer";
import { settings } from "./settings";

interface TreeState {
  roots: Entry[];
  expanded: Record<string, boolean>;
  children: Record<string, Entry[]>;
  loading: Record<string, boolean>;
}

const [state, setState] = createStore<TreeState>({
  roots: [],
  expanded: {},
  children: {},
  loading: {},
});

// Per-path monotonic sequence token (same pattern as explorer.ts's loadSeq):
// only the most recent expand() for a given path may commit, so a refresh
// that starts while an earlier fetch for the same path is still in flight
// supersedes it instead of being dropped.
const expandSeq = new Map<string, number>();

// Always re-fetches on expand (no stale-cache handling) — this is the only
// refresh mechanism for the tree.
async function expand(path: string): Promise<void> {
  const seq = (expandSeq.get(path) ?? 0) + 1;
  expandSeq.set(path, seq);
  setState("loading", path, true);
  try {
    const entries = await readDirectory(path, settings.showHidden());
    if (expandSeq.get(path) !== seq) return;
    setState(
      "children",
      path,
      entries.filter((e) => e.is_dir),
    );
    setState("expanded", path, true);
  } catch (e) {
    if (expandSeq.get(path) !== seq) return;
    explorer.setError(String(e));
  } finally {
    if (expandSeq.get(path) === seq) setState("loading", path, false);
  }
}

// Scalar counterpart of expandSeq for the single roots list: only the most
// recent loadRoots() may commit.
let rootsSeq = 0;

async function loadRoots(): Promise<void> {
  const seq = ++rootsSeq;
  try {
    const roots = await listRoots();
    if (seq !== rootsSeq) return;
    setState("roots", roots);
  } catch (e) {
    if (seq !== rootsSeq) return;
    explorer.setError(String(e));
  }
}

export const tree = {
  state,

  // Fetches the filesystem roots (drives/volumes); all start collapsed.
  async init(): Promise<void> {
    await loadRoots();
  },

  async toggle(path: string): Promise<void> {
    if (state.expanded[path]) {
      setState("expanded", path, false);
      return;
    }
    await expand(path);
  },

  // Re-fetches the roots list plus children of every expanded directory
  // (same always-refetch strategy as toggle/expand). Re-fetching roots is
  // the manual path for picking up plugged/unplugged volumes.
  async refreshExpanded(): Promise<void> {
    const paths = Object.keys(state.expanded).filter((p) => state.expanded[p]);
    await Promise.all([loadRoots(), ...paths.map((p) => expand(p))]);
  },
};
