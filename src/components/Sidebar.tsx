import { createSelector, For } from "solid-js";
import type { Entry } from "../lib/ipc";
import styles from "./Sidebar.module.css";
import { TreeNode } from "./TreeNode";

interface SidebarProps {
  roots: Entry[];
  expanded: Record<string, boolean>;
  children: Record<string, Entry[]>;
  loading: Record<string, boolean>;
  currentPath: string;
  onToggle(path: string): void;
  onNavigate(path: string): void;
  onDropMove(sourcePaths: string[], targetDirPath: string): void;
}

// Dumb wrapper: no reference to the tree/explorer stores, data comes in via
// props only (wired in App.tsx).
export function Sidebar(props: SidebarProps) {
  // O(2) updates on navigation instead of re-running every node's effect
  const isSelected = createSelector(() => props.currentPath);

  return (
    <nav class={styles.sidebar}>
      <For each={props.roots}>
        {(root) => (
          <TreeNode
            entry={root}
            depth={0}
            expanded={props.expanded}
            children={props.children}
            loading={props.loading}
            isSelected={isSelected}
            onToggle={props.onToggle}
            onNavigate={props.onNavigate}
            onDropMove={props.onDropMove}
          />
        )}
      </For>
    </nav>
  );
}
