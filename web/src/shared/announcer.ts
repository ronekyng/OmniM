import { t } from './i18n';

/** A11Y §9 (UI-A11Y-08): live-region announcement bus.
 *
 *  The two severity regions are rendered once by `LiveAnnouncer` and stay
 *  mounted; messages are never merged into toast/listening regions. Rapid
 *  events can be coalesced (`announceMerged`) and progress milestones are
 *  throttled to at most one per 2 s. */
export type Politeness = 'polite' | 'assertive';

export type Announcement = {
  id: number;
  text: string;
  politeness: Politeness;
};

type Listener = (announcement: Announcement) => void;

const listeners = new Set<Listener>();
let nextId = 1;

export function subscribeAnnouncements(listener: Listener): () => void {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

export function announce(text: string, politeness: Politeness = 'polite'): void {
  const trimmed = text.trim();
  if (!trimmed) return;
  const announcement = { id: nextId, text: trimmed, politeness };
  nextId += 1;
  for (const listener of listeners) listener(announcement);
}

type PendingMerged = {
  timer: ReturnType<typeof setTimeout>;
  text: string;
  politeness: Politeness;
};

const merged = new Map<string, PendingMerged>();

/** Coalesce rapid changes on one channel (e.g. arrow-key selection) into the
 *  latest message. */
export function announceMerged(
  channel: string,
  text: string,
  politeness: Politeness = 'polite',
  delayMs = 80,
): void {
  const previous = merged.get(channel);
  if (previous) clearTimeout(previous.timer);
  const timer = setTimeout(() => {
    const current = merged.get(channel);
    merged.delete(channel);
    if (current) announce(current.text, current.politeness);
  }, delayMs);
  merged.set(channel, { timer, text, politeness });
}

const PROGRESS_THROTTLE_MS = 2_000;
let progressLastAt = 0;
let progressPending: { phase: string; percent: number } | null = null;
let progressTimer: ReturnType<typeof setTimeout> | null = null;
let progressLastText = '';

function flushProgress(): void {
  progressTimer = null;
  const pending = progressPending;
  progressPending = null;
  if (!pending) return;
  const percent = Math.max(0, Math.min(100, Math.round(pending.percent)));
  const text = t('a11y.announce.progress', { phase: pending.phase, percent });
  progressLastAt = Date.now();
  if (text !== progressLastText) {
    progressLastText = text;
    announce(text, 'polite');
  }
}

/** Progress milestones: leading calls announce immediately, later calls merge
 *  into one trailing announcement at least 2 s apart. */
export function announceProgress(phase: string, percent: number): void {
  progressPending = { phase, percent };
  const elapsed = Date.now() - progressLastAt;
  if (elapsed >= PROGRESS_THROTTLE_MS) {
    if (progressTimer) {
      clearTimeout(progressTimer);
      progressTimer = null;
    }
    flushProgress();
    return;
  }
  if (!progressTimer) {
    progressTimer = setTimeout(flushProgress, PROGRESS_THROTTLE_MS - elapsed);
  }
}

/** Test hook: reset throttle/dedupe state between unit tests. */
export function resetAnnouncerState(): void {
  if (progressTimer) clearTimeout(progressTimer);
  progressTimer = null;
  progressPending = null;
  progressLastAt = 0;
  progressLastText = '';
  for (const pending of merged.values()) clearTimeout(pending.timer);
  merged.clear();
}
