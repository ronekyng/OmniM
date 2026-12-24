/** Domain-aware catalog drag-to-place contract (IA_SHELL §3.6). */
export function isDomainDropAllowed(
  payloadDomain: string | null | undefined,
  activeDomain: string | null | undefined,
): boolean {
  if (!payloadDomain || !activeDomain) return true;
  return payloadDomain === activeDomain;
}
