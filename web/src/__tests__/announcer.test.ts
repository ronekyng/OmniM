// @vitest-environment jsdom
// A11Y §9 (UI-A11Y-08): live announcement bus — severity channels, rapid-event
// coalescing, and the 2 s progress throttle.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import {
  announce,
  announceMerged,
  announceProgress,
  resetAnnouncerState,
  subscribeAnnouncements,
  type Announcement,
} from '../shared/announcer';
import { setLocale } from '../shared/i18n';

describe('live announcements (UI-A11Y-08)', () => {
  beforeEach(() => {
    vi.useFakeTimers();
    vi.setSystemTime(new Date('2026-12-17T10:00:00Z'));
    resetAnnouncerState();
    setLocale('en-US');
  });

  afterEach(() => {
    resetAnnouncerState();
    vi.useRealTimers();
  });

  it('routes polite and assertive messages to separate channels', () => {
    const seen: Announcement[] = [];
    const off = subscribeAnnouncements((a) => seen.push(a));
    announce('Project saved at 10:00:00', 'polite');
    announce('Save failed: disk full', 'assertive');
    off();
    expect(seen.map((a) => [a.politeness, a.text])).toEqual([
      ['polite', 'Project saved at 10:00:00'],
      ['assertive', 'Save failed: disk full'],
    ]);
  });

  it('coalesces rapid events on one channel into the latest text', () => {
    const seen: string[] = [];
    const off = subscribeAnnouncements((a) => seen.push(a.text));
    announceMerged('selection', 'first');
    vi.advanceTimersByTime(40);
    announceMerged('selection', 'second');
    vi.advanceTimersByTime(40);
    announceMerged('selection', 'third');
    expect(seen).toEqual([]);
    vi.advanceTimersByTime(80);
    expect(seen).toEqual(['third']);
    off();
  });

  it('throttles progress milestones to one per 2 seconds and keeps the latest', () => {
    const seen: string[] = [];
    const off = subscribeAnnouncements((a) => seen.push(a.text));
    announceProgress('IFC import', 10);
    expect(seen).toHaveLength(1);
    expect(seen[0]).toContain('IFC import, 10%');
    vi.advanceTimersByTime(500);
    announceProgress('IFC import', 40);
    announceProgress('IFC import', 60);
    expect(seen).toHaveLength(1);
    vi.advanceTimersByTime(1500);
    expect(seen).toHaveLength(2);
    expect(seen[1]).toContain('IFC import, 60%');
    // Same text is deduplicated even after the throttle window.
    announceProgress('IFC import', 60);
    expect(seen).toHaveLength(2);
    off();
  });
});
