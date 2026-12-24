/** DESIGN_SYSTEM §9 (UI-DS-10): the component inventory and its state matrix.
 *  Every registered component declares all eight states, sizes, semantic
 *  tokens, keyboard behaviour, accessibility semantics and documentation. */
export const COMPONENT_STATES = [
  'default', 'hover', 'active', 'selected', 'disabled', 'focus', 'loading', 'error',
] as const;

export type ComponentState = (typeof COMPONENT_STATES)[number];

export type ComponentContract = {
  name: string;
  className: string;
  states: readonly ComponentState[];
  sizes: readonly ('sm' | 'md' | 'lg')[];
  tokens: readonly string[];
  keyboard: string;
  aria: string;
  doc: string;
};

const INVENTORY: readonly [name: string, className: string, sizes: ComponentContract['sizes'], keyboard: string, aria: string][] = [
  ['Button', 'ui-button', ['sm', 'md'], 'Enter/Space activates', 'button role, aria-busy, aria-invalid'],
  ['IconButton', 'ui-icon-button', ['sm', 'md'], 'Enter/Space activates', 'aria-label, 24 px target'],
  ['SplitButton', 'ui-split-button', ['sm', 'md'], 'Enter activates, ArrowDown menu', 'aria-haspopup, aria-expanded'],
  ['Select', 'ui-select', ['sm', 'md'], 'Arrow keys/Enter', 'combobox/listbox semantics'],
  ['Combobox', 'ui-combobox', ['sm', 'md'], 'Arrow keys/Enter/Escape', 'aria-expanded, aria-activedescendant'],
  ['NumberField', 'ui-number-field', ['sm', 'md'], 'ArrowUp/Down steps', 'aria-valuemin/max, unit in label'],
  ['TextField', 'ui-text-field', ['sm', 'md'], 'text entry', 'label association, aria-invalid'],
  ['Checkbox', 'ui-checkbox', ['sm', 'md'], 'Space toggles', 'aria-checked'],
  ['Radio', 'ui-radio', ['sm', 'md'], 'Arrow keys move group', 'radiogroup/radio, aria-checked'],
  ['Switch', 'ui-switch', ['sm', 'md'], 'Space toggles', 'role=switch, aria-checked'],
  ['Slider', 'ui-slider', ['sm', 'md'], 'Arrow keys adjust', 'role=slider, aria-valuenow'],
  ['Tabs', 'ui-tabs', ['sm', 'md'], 'Arrow keys switch, Home/End', 'tablist/tab/tabpanel, aria-selected'],
  ['Tree', 'ui-tree', ['md'], 'Arrows, Home/End, F2, ContextMenu', 'tree/treeitem, aria-level/expanded/selected'],
  ['Table', 'ui-table', ['md'], 'Arrow navigation in grid', 'table/row/columnheader/cell'],
  ['Panel', 'ui-panel', ['md', 'lg'], 'Tab order', 'region, aria-label'],
  ['Tooltip', 'ui-tooltip', ['sm'], 'Escape dismiss', 'aria-describedby'],
  ['Popover', 'ui-popover', ['md'], 'Escape closes', 'dialog or region, aria-modal when modal'],
  ['ContextMenu', 'ui-context-menu', ['md'], 'Arrows, Enter, Escape', 'menu/menuitem, focus restore'],
  ['Dialog', 'ui-dialog', ['md', 'lg'], 'Esc closes, Tab trapped', 'dialog, aria-modal, aria-labelledby'],
  ['ConfirmDialog', 'ui-confirm-dialog', ['md'], 'Esc cancel, Enter confirm', 'alertdialog, aria-describedby'],
  ['Toast', 'ui-toast', ['md'], 'dismiss button', 'status/alert, aria-live'],
  ['Skeleton', 'ui-skeleton', ['md'], 'non-interactive', 'aria-hidden or aria-busy on host'],
  ['EmptyState', 'ui-empty-state', ['md'], 'action when present', 'heading + text alternative'],
  ['ProgressBar', 'ui-progress', ['sm', 'md'], 'non-interactive', 'progressbar, aria-valuenow/min/max'],
  ['Banner', 'ui-banner', ['md'], 'action when present', 'status or alert, aria-live'],
  ['StatusBar', 'ui-status-bar', ['md'], 'non-interactive regions', 'status slots independently labelled'],
  ['Badge', 'ui-badge', ['sm'], 'non-interactive', 'text alternative / aria-label'],
];

export const COMPONENT_CONTRACT: readonly ComponentContract[] = INVENTORY.map(
  ([name, className, sizes, keyboard, aria]) => ({
    name,
    className,
    states: COMPONENT_STATES,
    sizes,
    tokens: [
      '--state-surface-default',
      '--state-border-default',
      '--state-text-default',
      '--state-accent-default',
      '--state-danger-default',
    ],
    keyboard,
    aria,
    doc: 'docs/specification/ui/DESIGN_SYSTEM.md §9',
  }),
);
