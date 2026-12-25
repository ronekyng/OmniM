import type { ComponentDef } from './types';

/** Case-insensitive filter for a domain panel's built-in component list. */
export function filterDomainComponents(
  components: ComponentDef[],
  query: string,
  category: string,
): ComponentDef[] {
  const needle = query.trim().toLowerCase();
  return components.filter((comp) => {
    if (category !== 'all' && comp.category !== category) return false;
    if (!needle) return true;
    const haystack = [
      comp.name,
      comp.category,
      comp.description,
      comp.standard_reference,
      comp.ifc_class,
      ...(comp.tags ?? []),
      ...(comp.params ?? []).map((p) => p.name),
    ]
      .join(' ')
      .toLowerCase();
    return haystack.includes(needle);
  });
}

/** Sorted, de-duplicated category options for the current domain. */
export function domainCategoryOptions(components: ComponentDef[]): string[] {
  return [...new Set(components.map((c) => c.category).filter(Boolean))].sort((a, b) =>
    a.localeCompare(b),
  );
}
