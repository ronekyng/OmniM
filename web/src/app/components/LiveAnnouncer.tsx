import { useEffect, useState } from 'react';
import { subscribeAnnouncements } from '../../shared/announcer';

/** A11Y §9 (UI-A11Y-08): dedicated polite/assertive live regions. They stay
 *  mounted and are independent from the toast/floating status surfaces. */
export function LiveAnnouncer() {
  const [polite, setPolite] = useState('');
  const [assertive, setAssertive] = useState('');

  useEffect(
    () =>
      subscribeAnnouncements((announcement) => {
        if (announcement.politeness === 'assertive') setAssertive(announcement.text);
        else setPolite(announcement.text);
      }),
    [],
  );

  return (
    <>
      <div
        className="sr-only"
        role="status"
        aria-live="polite"
        aria-atomic="true"
        data-testid="a11y-live-polite"
      >
        {polite}
      </div>
      <div
        className="sr-only"
        role="alert"
        aria-live="assertive"
        aria-atomic="true"
        data-testid="a11y-live-assertive"
      >
        {assertive}
      </div>
    </>
  );
}
