import { describe, expect, it } from 'vitest';
import { domainCategoryOptions, filterDomainComponents } from '../shared/domainFilter';
import { isDomainDropAllowed } from '../shared/domainDrop';
import type { ComponentDef } from '../shared/types';

function comp(overrides: Partial<ComponentDef> & Pick<ComponentDef, 'id' | 'name' | 'category'>): ComponentDef {
  return {
    description: '',
    params: [],
    feature_tree_id: '',
    connectors: [],
    allowed_materials: [],
    default_material: '',
    ifc_class: 'IfcBuildingElementProxy',
    standard_reference: '',
    tags: [],
    domain: 'building',
    properties: {},
    published: true,
    ...overrides,
  };
}

const param = (name: string) => ({
  name,
  param_type: 0,
  default_value: 6000,
  min_value: 0,
  max_value: 100000,
  step: 1,
  unit: 'mm',
  formula: '',
  choices: [],
  description: '',
});

const catalog = [
  comp({ id: 'c1', name: 'Steel-Beam-IPE', category: 'Structural', standard_reference: 'EN 10365', tags: ['steel'], params: [param('length')] }),
  comp({ id: 'c2', name: 'Concrete-Column-Rect', category: 'Structural', description: 'reinforced column' }),
  comp({ id: 'c3', name: 'Window-Fixed', category: 'Architecture', standard_reference: 'GB/T 8478' }),
];

describe('domain panel filters', () => {
  it('matches name, tags, standard reference and parameter names case-insensitively', () => {
    expect(filterDomainComponents(catalog, 'steel', 'all').map((c) => c.id)).toEqual(['c1']);
    expect(filterDomainComponents(catalog, 'EN 10365', 'all').map((c) => c.id)).toEqual(['c1']);
    expect(filterDomainComponents(catalog, 'LENGTH', 'all').map((c) => c.id)).toEqual(['c1']);
    expect(filterDomainComponents(catalog, 'gb/t 8478', 'all').map((c) => c.id)).toEqual(['c3']);
  });

  it('combines search with category and handles empty results', () => {
    expect(filterDomainComponents(catalog, '', 'Structural').map((c) => c.id)).toEqual(['c1', 'c2']);
    expect(filterDomainComponents(catalog, 'steel', 'Architecture')).toEqual([]);
    expect(filterDomainComponents(catalog, '  ', 'all')).toHaveLength(3);
  });

  it('offers sorted unique category options', () => {
    expect(domainCategoryOptions(catalog)).toEqual(['Architecture', 'Structural']);
  });
});

describe('domain-aware drag-to-place', () => {
  it('accepts matching or legacy payloads and rejects mismatched domains', () => {
    expect(isDomainDropAllowed('building', 'building')).toBe(true);
    expect(isDomainDropAllowed(undefined, 'building')).toBe(true);
    expect(isDomainDropAllowed('mechanical', 'building')).toBe(false);
  });
});
