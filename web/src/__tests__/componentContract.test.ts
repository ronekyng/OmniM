import { describe, expect, it } from 'vitest';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { COMPONENT_CONTRACT, COMPONENT_STATES } from '../shared/componentContract';

const REQUIRED = [
  'Button', 'IconButton', 'SplitButton', 'Select', 'Combobox', 'NumberField',
  'TextField', 'Checkbox', 'Radio', 'Switch', 'Slider', 'Tabs', 'Tree', 'Table',
  'Panel', 'Tooltip', 'Popover', 'ContextMenu', 'Dialog', 'ConfirmDialog',
  'Toast', 'Skeleton', 'EmptyState', 'ProgressBar', 'Banner', 'StatusBar', 'Badge',
];

describe('component inventory (UI-DS-10)', () => {
  it('registers every minimum component with all eight states', () => {
    expect(COMPONENT_CONTRACT.map((c) => c.name)).toEqual(REQUIRED);
    for (const component of COMPONENT_CONTRACT) {
      expect([...component.states], component.name).toEqual([...COMPONENT_STATES]);
      expect(component.sizes.length, `${component.name} sizes`).toBeGreaterThan(0);
      expect(component.tokens.length, `${component.name} tokens`).toBeGreaterThan(0);
      expect(component.keyboard, `${component.name} keyboard`).toBeTruthy();
      expect(component.aria, `${component.name} aria`).toBeTruthy();
    }
  });

  it('declares each component class and all states in the stylesheet and inventory doc', () => {
    const css = readFileSync(join(process.cwd(), 'src', 'ui.css'), 'utf8');
    const zh = readFileSync(join(process.cwd(), '..', 'docs/guides/COMPONENT_INVENTORY.zh-CN.md'), 'utf8');
    const en = readFileSync(join(process.cwd(), '..', 'docs/guides/COMPONENT_INVENTORY.md'), 'utf8');
    for (const component of COMPONENT_CONTRACT) {
      expect(css.includes(`.${component.className}`), `${component.name} css`).toBe(true);
      expect(zh.includes(component.name), `zh ${component.name}`).toBe(true);
      expect(en.includes(component.name), `en ${component.name}`).toBe(true);
    }
    for (const state of ['hover', 'active', 'selected', 'disabled', 'focus', 'loading', 'error']) {
      expect(css.includes(state), `css state ${state}`).toBe(true);
    }
  });
});
