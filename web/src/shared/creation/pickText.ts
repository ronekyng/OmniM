import type { PickMode } from '../types/creation';
import { t } from '../i18n';

type HintFn = (o: { clicks: number }) => string;

export const PICK_TEXT: Record<PickMode['mode'], HintFn[]> = {
  polyline: [
    () => t('create.pick.path.first'),
    () => t('create.pick.path.next'),
    () => t('create.pick.path.next'),
  ],
  polygon: [
    () => t('create.pick.poly.first'),
    () => t('create.pick.poly.second'),
    () => t('create.pick.poly.third'),
    (o) => t('create.pick.poly.close', { n: o.clicks + 1 }),
  ],
  segment: [
    () => t('create.pick.seg.start'),
    () => t('create.pick.seg.end'),
  ],
  place: [
    () => t('create.pick.place'),
  ],
};

export function defaultHintText(mode: PickMode): string {
  const steps = PICK_TEXT[mode.mode] ?? PICK_TEXT.place;
  return steps[steps.length - 1]({ clicks: 0 });
}