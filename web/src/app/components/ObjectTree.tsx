import { useMemo, useRef, useState, useEffect, useCallback } from 'react';
import { useI18n } from '../../shared/i18n';
import type { TreeNode } from '../../shared/types';
import { colorForType } from './typeColors';
import { IcoChevronDown, IcoChevronRight } from './Icons';

type ObjectTreeProps = {
  nodes: TreeNode[];
  selectedIds?: readonly string[];
  onSelectionChanged?: (ids: string[]) => void;
  onDoubleClick?: (id: string) => void;
  onCreateChild?: (parentId: string) => void;
  onDuplicate?: (id: string) => void;
  onDelete?: (id: string) => void;
  onReparent?: (childId: string, newParentId: string | null) => void;
  onEditComponent?: (id: string) => void;
  onRename?: (id: string, name: string) => void;
};

/** PERFORMANCE §7 (UI-PRF-07): fixed-height virtual rows. 5000 nodes are
 *  flattened to a window of visible rows so scrolling never mounts the whole
 *  tree. Row height is fixed in CSS/JS so `scrollTop` maps directly to index. */
const ROW_HEIGHT = 48;
const OVERSCAN = 24;

type FlatRow = {
  node: TreeNode;
  level: number;
  hasChildren: boolean;
  expanded: boolean;
};

function findNode(nodes: TreeNode[], id: string): TreeNode | undefined {
  for (const node of nodes) {
    if (node.id === id) return node;
    const nested = findNode(node.children, id);
    if (nested) return nested;
  }
  return undefined;
}

function filterTree(nodes: TreeNode[], query: string): TreeNode[] {
  const q = query.toLowerCase().trim();
  if (!q) return nodes;
  return nodes.reduce<TreeNode[]>((acc, node) => {
    const matches =
      node.name.toLowerCase().includes(q) ||
      node.object_type.toLowerCase().includes(q) ||
      node.ifc_class.toLowerCase().includes(q);
    const filteredChildren = filterTree(node.children, query);
    if (matches || filteredChildren.length > 0) {
      acc.push({
        ...node,
        children: matches ? node.children : filteredChildren,
      });
    }
    return acc;
  }, []);
}

function flattenVisible(
  nodes: TreeNode[],
  isCollapsed: (id: string) => boolean,
): FlatRow[] {
  const rows: FlatRow[] = [];
  const walk = (list: TreeNode[], level: number) => {
    for (const node of list) {
      const hasChildren = node.children.length > 0;
      const expanded = hasChildren && !isCollapsed(node.id);
      rows.push({ node, level, hasChildren, expanded });
      if (hasChildren && expanded) walk(node.children, level + 1);
    }
  };
  walk(nodes, 1);
  return rows;
}

function isDescendantOfAny(nodes: TreeNode[], nodeId: string, targetId: string): boolean {
  for (const node of nodes) {
    if (node.id === nodeId) {
      return hasDescendant(node, targetId);
    }
    const found = isDescendantOfAny(node.children, nodeId, targetId);
    if (found) return true;
  }
  return false;
}

function hasDescendant(node: TreeNode, targetId: string): boolean {
  for (const child of node.children) {
    if (child.id === targetId) return true;
    if (hasDescendant(child, targetId)) return true;
  }
  return false;
}

type TreeRowProps = {
  node: TreeNode;
  allNodes: TreeNode[];
  rowIndex: number;
  level: number;
  hasChildren: boolean;
  expanded: boolean;
  selectedIds?: readonly string[];
  onSelectionChanged: (ids: string[]) => void;
  onRangeSelect: (anchorId: string, targetId: string) => boolean;
  onDoubleClick: (id: string) => void;
  onContextMenu: (e: React.MouseEvent) => void;
  onKeyboardContextMenu: (nodeId: string) => void;
  onCreateChild?: (parentId: string) => void;
  onDuplicate?: (id: string) => void;
  onDelete?: (id: string) => void;
  onReparent?: (childId: string, newParentId: string | null) => void;
  onRename?: (id: string, name: string) => void;
  onToggle: (id: string) => void;
  onKeyAction: (
    action: 'down' | 'up' | 'home' | 'end' | 'right' | 'left',
    rowIndex: number,
  ) => void;
  dragNodeId: string | null;
  setDragNodeId: (id: string | null) => void;
  focusedId: string | null;
  setFocusedId: (id: string) => void;
  anchorId: string | null;
  setAnchorId: (id: string) => void;
};

function ObjectTreeRow({
  node,
  allNodes,
  rowIndex,
  level,
  hasChildren,
  expanded,
  selectedIds,
  onSelectionChanged,
  onRangeSelect,
  onDoubleClick,
  onContextMenu,
  onKeyboardContextMenu,
  onCreateChild,
  onDuplicate,
  onDelete,
  onReparent,
  onRename,
  onToggle,
  onKeyAction,
  dragNodeId,
  setDragNodeId,
  focusedId,
  setFocusedId,
  anchorId,
  setAnchorId,
}: TreeRowProps) {
  const { t } = useI18n();
  const color = colorForType(node.ifc_class || node.object_type);
  const hexColor = '#' + color.toString(16).padStart(6, '0');
  const isSelected = selectedIds?.includes(node.id) ?? false;
  const [dragOver, setDragOver] = useState(false);
  const [editing, setEditing] = useState(false);
  const [draftName, setDraftName] = useState(node.name);
  const renameRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    if (editing) {
      renameRef.current?.focus();
      renameRef.current?.select();
    }
  }, [editing]);

  const beginRename = () => {
    setDraftName(node.name);
    setEditing(true);
  };
  const commitRename = () => {
    const next = draftName.trim();
    setEditing(false);
    if (next && next !== node.name) onRename?.(node.id, next);
  };

  const select = useCallback(() => {
    onSelectionChanged([node.id]);
    setFocusedId(node.id);
  }, [node.id, onSelectionChanged, setFocusedId]);

  const handleTreeKeyDown = (event: React.KeyboardEvent<HTMLLIElement>) => {
    if (event.target !== event.currentTarget) return;
    if (event.key === 'ArrowDown') {
      event.preventDefault();
      onKeyAction('down', rowIndex);
    } else if (event.key === 'ArrowUp') {
      event.preventDefault();
      onKeyAction('up', rowIndex);
    } else if (event.key === 'Home') {
      event.preventDefault();
      onKeyAction('home', rowIndex);
    } else if (event.key === 'End') {
      event.preventDefault();
      onKeyAction('end', rowIndex);
    } else if (event.key === 'ArrowRight') {
      event.preventDefault();
      onKeyAction('right', rowIndex);
    } else if (event.key === 'ArrowLeft') {
      event.preventDefault();
      onKeyAction('left', rowIndex);
    } else if (event.key === 'Enter' || event.key === ' ') {
      event.preventDefault();
      select();
    } else if (event.key === 'F2') {
      event.preventDefault();
      beginRename();
    } else if (event.key === 'ContextMenu' || (event.shiftKey && event.key === 'F10')) {
      event.preventDefault();
      onKeyboardContextMenu(node.id);
    }
  };

  const handleDragStart = useCallback(
    (e: React.DragEvent) => {
      e.dataTransfer.setData('text/plain', node.id);
      e.dataTransfer.effectAllowed = 'move';
      setDragNodeId(node.id);
    },
    [node.id, setDragNodeId],
  );

  const handleDragOver = useCallback(
    (e: React.DragEvent) => {
      if (!dragNodeId || dragNodeId === node.id) return;
      if (isDescendantOfAny(allNodes, node.id, dragNodeId)) return;
      e.preventDefault();
      e.dataTransfer.dropEffect = 'move';
      setDragOver(true);
    },
    [dragNodeId, node.id, allNodes],
  );

  const handleDragLeave = useCallback(() => {
    setDragOver(false);
  }, []);

  const handleDrop = useCallback(
    (e: React.DragEvent) => {
      e.preventDefault();
      setDragOver(false);
      const childId = e.dataTransfer.getData('text/plain');
      if (!childId || childId === node.id) return;
      if (isDescendantOfAny(allNodes, childId, node.id)) return;
      onReparent?.(childId, node.id);
      setDragNodeId(null);
    },
    [node.id, allNodes, onReparent, setDragNodeId],
  );

  const handleDragEnd = useCallback(() => {
    setDragOver(false);
    setDragNodeId(null);
  }, [setDragNodeId]);

  return (
    <li
      className={`tree-node${isSelected ? ' selected' : ''}${dragOver ? ' drag-over' : ''}`}
      role="treeitem"
      aria-level={level}
      aria-selected={isSelected}
      aria-expanded={hasChildren ? expanded : undefined}
      aria-posinset={rowIndex + 1}
      tabIndex={focusedId === node.id ? 0 : -1}
      data-node-id={node.id}
      data-row-index={rowIndex}
      draggable={!editing}
      style={{
        position: 'absolute',
        top: rowIndex * ROW_HEIGHT,
        height: ROW_HEIGHT,
        insetInlineStart: 0,
        insetInlineEnd: 0,
        paddingInlineStart: 10 + (level - 1) * 14,
      }}
      onFocus={() => setFocusedId(node.id)}
      onKeyDown={handleTreeKeyDown}
      onClick={(e) => {
        e.stopPropagation();
        const ctrl = e.ctrlKey || e.metaKey;
        // INTERACTION §3: Shift+click range-selects within the visible tree.
        if (e.shiftKey && !ctrl && anchorId && anchorId !== node.id) {
          if (onRangeSelect(anchorId, node.id)) {
            setAnchorId(node.id);
            setFocusedId(node.id);
            e.currentTarget.focus();
            return;
          }
        }
        if (ctrl) {
          const current = new Set(selectedIds ?? []);
          current.has(node.id) ? current.delete(node.id) : current.add(node.id);
          onSelectionChanged([...current]);
        } else {
          onSelectionChanged([node.id]);
        }
        setAnchorId(node.id);
        setFocusedId(node.id);
        e.currentTarget.focus();
      }}
      onDoubleClick={(e) => {
        e.stopPropagation();
        beginRename();
      }}
      onContextMenu={(e) => {
        e.preventDefault();
        e.stopPropagation();
        onContextMenu(e);
      }}
      onDragStart={handleDragStart}
      onDragOver={handleDragOver}
      onDragLeave={handleDragLeave}
      onDrop={handleDrop}
      onDragEnd={handleDragEnd}
    >
      {hasChildren ? (
        <button
          type="button"
          className="tree-toggle"
          data-tree-toggle
          aria-label={expanded ? 'Collapse' : 'Expand'}
          aria-expanded={expanded}
          onClick={(e) => {
            e.stopPropagation();
            onToggle(node.id);
          }}
        >
          {expanded ? <IcoChevronDown size={12} /> : <IcoChevronRight size={12} />}
        </button>
      ) : (
        <span className="tree-toggle-spacer" />
      )}
      <span className="tree-dot" style={{ background: hexColor }} />
      <div className="tree-info">
        {editing ? (
          <input
            ref={renameRef}
            className="tree-rename"
            aria-label={t('tree.object_name')}
            value={draftName}
            onClick={(e) => e.stopPropagation()}
            onChange={(e) => setDraftName(e.target.value)}
            onBlur={commitRename}
            onKeyDown={(e) => {
              e.stopPropagation();
              if (e.key === 'Enter') {
                e.preventDefault();
                commitRename();
              } else if (e.key === 'Escape') {
                e.preventDefault();
                setEditing(false);
              }
            }}
          />
        ) : (
          <div className="tree-name">{node.name || 'Unnamed'}</div>
        )}
        <div className="tree-meta">{node.ifc_class || node.object_type}</div>
      </div>
    </li>
  );
}

export function ObjectTree({
  nodes,
  selectedIds,
  onSelectionChanged,
  onDoubleClick,
  onCreateChild,
  onDuplicate,
  onDelete,
  onReparent,
  onEditComponent,
  onRename,
}: ObjectTreeProps) {
  const { t } = useI18n();
  const onSelectionChangedRef = useRef(onSelectionChanged);
  const onDblRef = useRef(onDoubleClick);
  const onCreateRef = useRef(onCreateChild);
  const onDupRef = useRef(onDuplicate);
  const onDelRef = useRef(onDelete);
  const onRepRef = useRef(onReparent);
  const onEditRef = useRef(onEditComponent);
  const onRenameRef = useRef(onRename);
  onSelectionChangedRef.current = onSelectionChanged;
  onDblRef.current = onDoubleClick;
  onCreateRef.current = onCreateChild;
  onDupRef.current = onDuplicate;
  onDelRef.current = onDelete;
  onRepRef.current = onReparent;
  onEditRef.current = onEditComponent;
  onRenameRef.current = onRename;

  const [searchQuery, setSearchQuery] = useState('');
  const [contextMenu, setContextMenu] = useState<{
    x: number;
    y: number;
    nodeId: string;
    viaKeyboard: boolean;
  } | null>(null);
  const [dragNodeId, setDragNodeId] = useState<string | null>(null);
  const [focusedId, setFocusedId] = useState<string | null>(null);
  const [anchorId, setAnchorId] = useState<string | null>(null);
  const [collapsedIds, setCollapsedIds] = useState<Set<string>>(() => new Set());
  const [range, setRange] = useState<{ start: number; end: number }>({ start: 0, end: 0 });
  const rangeRef = useRef({ start: 0, end: 0 });
  const [viewportHeight, setViewportHeight] = useState(0);

  const contextMenuRef = useRef<HTMLDivElement>(null);
  const searchRef = useRef<HTMLInputElement>(null);
  const treeRef = useRef<HTMLUListElement>(null);
  const scrollRef = useRef<HTMLDivElement>(null);
  const previousFocusedRef = useRef<string | null>(null);
  const pendingFocusRef = useRef<string | null>(null);
  const scrollRafRef = useRef<number | null>(null);

  const filtered = useMemo(() => filterTree(nodes, searchQuery), [nodes, searchQuery]);
  const rows = useMemo(
    () => flattenVisible(filtered, (id) => collapsedIds.has(id)),
    [filtered, collapsedIds],
  );
  const visibleIds = useMemo(() => new Set(rows.map((row) => row.node.id)), [rows]);

  const { start, end } = range;
  const windowRows = rows.slice(start, end);

  /** Recompute the mounted window only when the visible range leaves it. */
  const syncRange = useCallback(
    (force: boolean) => {
      const el = scrollRef.current;
      if (!el) return;
      const total = rows.length;
      const height = el.clientHeight || viewportHeight || 480;
      const maxTop = Math.max(0, total * ROW_HEIGHT - height);
      let top = el.scrollTop;
      if (top > maxTop) {
        top = maxTop;
        el.scrollTop = maxTop;
      }
      const first = Math.floor(top / ROW_HEIGHT);
      const visibleCount = Math.ceil(height / ROW_HEIGHT) + 1;
      const visibleEnd = Math.min(total, first + visibleCount);
      const current = rangeRef.current;
      if (!force && current.start <= first && current.end >= visibleEnd) return;
      const next = {
        start: Math.max(0, first - OVERSCAN),
        end: Math.min(total, first + visibleCount + OVERSCAN),
      };
      rangeRef.current = next;
      setRange(next);
    },
    [rows.length, viewportHeight],
  );

  useEffect(() => {
    const el = scrollRef.current;
    if (!el) return;
    const sync = () => setViewportHeight(el.clientHeight);
    sync();
    const observer = new ResizeObserver(sync);
    observer.observe(el);
    return () => observer.disconnect();
  }, []);

  useEffect(() => {
    return () => {
      if (scrollRafRef.current !== null) cancelAnimationFrame(scrollRafRef.current);
    };
  }, []);

  const handleScroll = useCallback(() => {
    if (scrollRafRef.current !== null) return;
    scrollRafRef.current = requestAnimationFrame(() => {
      scrollRafRef.current = null;
      syncRange(false);
    });
  }, [syncRange]);

  // A new search starts at the top of its result list.
  useEffect(() => {
    const el = scrollRef.current;
    if (el) el.scrollTop = 0;
    syncRange(true);
  }, [searchQuery]); // eslint-disable-line react-hooks/exhaustive-deps

  // Recompute/clamp the window when the list or viewport size changes.
  useEffect(() => {
    syncRange(true);
  }, [syncRange, rows.length]);

  const focusRowIndex = useCallback(
    (index: number) => {
      const row = rows[index];
      if (!row) return;
      const el = scrollRef.current;
      if (el) {
        const top = index * ROW_HEIGHT;
        const bottom = top + ROW_HEIGHT;
        let nextTop = el.scrollTop;
        if (top < el.scrollTop) nextTop = top;
        else if (bottom > el.scrollTop + el.clientHeight) nextTop = bottom - el.clientHeight;
        if (nextTop !== el.scrollTop) {
          el.scrollTop = nextTop;
          syncRange(false);
        }
      }
      pendingFocusRef.current = row.node.id;
      setFocusedId(row.node.id);
      const existing = treeRef.current?.querySelector<HTMLElement>(
        `[data-node-id="${CSS.escape(row.node.id)}"]`,
      );
      if (existing) {
        existing.focus();
        pendingFocusRef.current = null;
      }
    },
    [rows, syncRange],
  );

  useEffect(() => {
    const id = pendingFocusRef.current;
    if (!id) return;
    const target = treeRef.current?.querySelector<HTMLElement>(
      `[data-node-id="${CSS.escape(id)}"]`,
    );
    if (target) {
      target.focus();
      pendingFocusRef.current = null;
    }
  });

  useEffect(() => {
    const previous = previousFocusedRef.current;
    const previousStillExists = previous ? Boolean(findNode(nodes, previous)) : true;
    let next = focusedId;
    if (!next || !findNode(nodes, next) || !visibleIds.has(next)) {
      next = rows[0]?.node.id ?? null;
    }
    previousFocusedRef.current = next;
    if (next !== focusedId) setFocusedId(next);
    // A11Y §4: if the focused row was removed, move focus to its neighbour.
    if (previous && !previousStillExists) {
      requestAnimationFrame(() => {
        if (document.activeElement && document.activeElement !== document.body) return;
        const target = next
          ? treeRef.current?.querySelector<HTMLElement>(`[data-node-id="${CSS.escape(next)}"]`)
          : null;
        target?.focus();
      });
    }
  }, [nodes, focusedId, visibleIds, rows]);

  const toggleCollapsed = useCallback((id: string) => {
    setCollapsedIds((previous) => {
      const next = new Set(previous);
      if (next.has(id)) next.delete(id);
      else next.add(id);
      return next;
    });
  }, []);

  const handleKeyAction = useCallback(
    (
      action: 'down' | 'up' | 'home' | 'end' | 'right' | 'left',
      rowIndex: number,
    ) => {
      const row = rows[rowIndex];
      if (!row) return;
      if (action === 'down') focusRowIndex(rowIndex + 1);
      else if (action === 'up') focusRowIndex(rowIndex - 1);
      else if (action === 'home') focusRowIndex(0);
      else if (action === 'end') focusRowIndex(rows.length - 1);
      else if (action === 'right') {
        if (row.hasChildren && !row.expanded) toggleCollapsed(row.node.id);
        else if (row.hasChildren) focusRowIndex(rowIndex + 1);
      } else if (action === 'left') {
        if (row.hasChildren && row.expanded) {
          toggleCollapsed(row.node.id);
        } else {
          for (let i = rowIndex - 1; i >= 0; i -= 1) {
            if (rows[i].level < row.level) {
              focusRowIndex(i);
              break;
            }
          }
        }
      }
    },
    [rows, focusRowIndex, toggleCollapsed],
  );

  const handleRangeSelect = useCallback(
    (fromId: string, toId: string): boolean => {
      const a = rows.findIndex((row) => row.node.id === fromId);
      const b = rows.findIndex((row) => row.node.id === toId);
      if (a < 0 || b < 0) return false;
      const [lo, hi] = a < b ? [a, b] : [b, a];
      onSelectionChangedRef.current?.(rows.slice(lo, hi + 1).map((row) => row.node.id));
      return true;
    },
    [rows],
  );

  const openContextMenu = useCallback(
    (nodeId: string, clientX: number, clientY: number, viaKeyboard: boolean) => {
      const menuWidth = 200;
      const menuHeight = 220;
      let x = clientX;
      let y = clientY;
      if (x + menuWidth > window.innerWidth) x = window.innerWidth - menuWidth - 4;
      if (y + menuHeight > window.innerHeight) y = window.innerHeight - menuHeight - 4;
      if (x < 0) x = 4;
      if (y < 0) y = 4;
      setContextMenu({ x, y, nodeId, viaKeyboard });
    },
    [],
  );

  const handleContextMenu = useCallback(
    (e: React.MouseEvent, nodeId: string) => {
      openContextMenu(nodeId, e.clientX, e.clientY, false);
    },
    [openContextMenu],
  );

  const handleKeyboardContextMenu = useCallback((nodeId: string) => {
    const row = document.querySelector<HTMLElement>(`[data-node-id="${CSS.escape(nodeId)}"]`);
    const rect = row?.getBoundingClientRect();
    openContextMenu(nodeId, rect?.left ?? 0, rect?.bottom ?? 0, true);
  }, [openContextMenu]);

  const closeContextMenu = useCallback(() => {
    setContextMenu((current) => {
      if (current) {
        document.querySelector<HTMLElement>(`[data-node-id="${CSS.escape(current.nodeId)}"]`)?.focus();
      }
      return null;
    });
  }, []);

  useEffect(() => {
    if (!contextMenu) return;
    const handleClick = (e: MouseEvent) => {
      if (contextMenuRef.current && !contextMenuRef.current.contains(e.target as Node)) {
        closeContextMenu();
      }
    };
    const handleKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') closeContextMenu();
    };
    if (contextMenu.viaKeyboard) {
      contextMenuRef.current?.querySelector<HTMLElement>('[role="menuitem"]')?.focus();
    }
    const timer = setTimeout(() => {
      document.addEventListener('mousedown', handleClick);
      document.addEventListener('keydown', handleKey);
    }, 0);
    return () => {
      clearTimeout(timer);
      document.removeEventListener('mousedown', handleClick);
      document.removeEventListener('keydown', handleKey);
    };
  }, [contextMenu, closeContextMenu]);

  const handleMenuKeyDown = useCallback((event: React.KeyboardEvent<HTMLDivElement>) => {
    const items = Array.from(
      event.currentTarget.querySelectorAll<HTMLElement>('[role="menuitem"]'),
    );
    const index = items.indexOf(document.activeElement as HTMLElement);
    if (event.key === 'ArrowDown') {
      event.preventDefault();
      items[(index + 1) % items.length]?.focus();
    } else if (event.key === 'ArrowUp') {
      event.preventDefault();
      items[(index - 1 + items.length) % items.length]?.focus();
    } else if (event.key === 'Home') {
      event.preventDefault();
      items[0]?.focus();
    } else if (event.key === 'End') {
      event.preventDefault();
      items[items.length - 1]?.focus();
    } else if (event.key === 'Escape') {
      event.preventDefault();
      closeContextMenu();
    }
  }, [closeContextMenu]);

  const handleFocus = useCallback(() => {
    if (contextMenu) onDblRef.current?.(contextMenu.nodeId);
    closeContextMenu();
  }, [contextMenu, closeContextMenu]);

  const handleProperties = useCallback(() => {
    if (contextMenu) onSelectionChangedRef.current?.([contextMenu.nodeId]);
    closeContextMenu();
  }, [contextMenu, closeContextMenu]);

  const handleCreateChild = useCallback(() => {
    if (contextMenu) onCreateRef.current?.(contextMenu.nodeId);
    closeContextMenu();
  }, [contextMenu, closeContextMenu]);

  const handleDuplicate = useCallback(() => {
    if (contextMenu) onDupRef.current?.(contextMenu.nodeId);
    closeContextMenu();
  }, [contextMenu, closeContextMenu]);

  const handleDelete = useCallback(() => {
    if (contextMenu) onDelRef.current?.(contextMenu.nodeId);
    closeContextMenu();
  }, [contextMenu, closeContextMenu]);

  const handleCopyId = useCallback(() => {
    if (contextMenu) navigator.clipboard.writeText(contextMenu.nodeId);
    closeContextMenu();
  }, [contextMenu, closeContextMenu]);

  const handleEditComponent = useCallback(() => {
    if (contextMenu) onEditRef.current?.(contextMenu.nodeId);
    closeContextMenu();
  }, [contextMenu, closeContextMenu]);

  useEffect(() => {
    const handleKey = (e: KeyboardEvent) => {
      if (e.key === '/' && !e.ctrlKey && !e.metaKey && document.activeElement !== searchRef.current) {
        e.preventDefault();
        searchRef.current?.focus();
      }
    };
    document.addEventListener('keydown', handleKey);
    return () => document.removeEventListener('keydown', handleKey);
  }, []);

  return (
    <div style={{ display: 'flex', flexDirection: 'column', height: '100%' }}>
      <div className="tree-search-wrap">
        <input
          ref={searchRef}
          className="tree-search"
          type="text"
          placeholder={t('tree.search_ph')}
          value={searchQuery}
          onChange={(e) => setSearchQuery(e.target.value)}
        />
      </div>
      <div
        ref={scrollRef}
        className="object-tree-scroll"
        onScroll={handleScroll}
      >
        <ul
          ref={treeRef}
          className="object-tree object-tree--virtual"
          role="tree"
          aria-label={t('tree.object_tree')}
          aria-multiselectable="true"
          style={{ height: rows.length * ROW_HEIGHT }}
        >
          {windowRows.map((row, i) => {
            const rowIndex = start + i;
            return (
              <ObjectTreeRow
                key={row.node.id}
                node={row.node}
                allNodes={nodes}
                rowIndex={rowIndex}
                level={row.level}
                hasChildren={row.hasChildren}
                expanded={row.expanded}
                selectedIds={selectedIds}
                onSelectionChanged={(ids) => onSelectionChangedRef.current?.(ids)}
                onRangeSelect={handleRangeSelect}
                onDoubleClick={(id) => onDblRef.current?.(id)}
                onContextMenu={(e) => handleContextMenu(e, row.node.id)}
                onKeyboardContextMenu={handleKeyboardContextMenu}
                onCreateChild={(id) => onCreateRef.current?.(id)}
                onDuplicate={(id) => onDupRef.current?.(id)}
                onDelete={(id) => onDelRef.current?.(id)}
                onReparent={(childId, newParentId) => onRepRef.current?.(childId, newParentId)}
                onRename={(id, name) => onRenameRef.current?.(id, name)}
                onToggle={toggleCollapsed}
                onKeyAction={handleKeyAction}
                dragNodeId={dragNodeId}
                setDragNodeId={setDragNodeId}
                focusedId={focusedId}
                setFocusedId={setFocusedId}
                anchorId={anchorId}
                setAnchorId={setAnchorId}
              />
            );
          })}
        </ul>
      </div>

      {contextMenu && (
        <div
          ref={contextMenuRef}
          className="tree-context-menu"
          role="menu"
          aria-label={t('tree.object_actions')}
          onKeyDown={handleMenuKeyDown}
          style={{
            position: 'fixed',
            left: contextMenu.x,
            top: contextMenu.y,
          }}
        >
          <button className="ctx-menu-item" role="menuitem" tabIndex={-1} onClick={handleFocus}>
            Focus in 3D
          </button>
          <button className="ctx-menu-item" role="menuitem" tabIndex={-1} onClick={handleProperties}>
            Properties
          </button>
          <button className="ctx-menu-item" role="menuitem" tabIndex={-1} onClick={handleEditComponent}>
            Edit Component
          </button>
          <button className="ctx-menu-item" role="menuitem" tabIndex={-1} onClick={handleCreateChild}>
            Create Child
          </button>
          <button className="ctx-menu-item" role="menuitem" tabIndex={-1} onClick={handleDuplicate}>
            Duplicate
          </button>
          <button className="ctx-menu-item" role="menuitem" tabIndex={-1} onClick={handleDelete}>
            Delete
          </button>
          <button className="ctx-menu-item" role="menuitem" tabIndex={-1} onClick={handleCopyId}>
            Copy ID
          </button>
        </div>
      )}
    </div>
  );
}

export default ObjectTree;
