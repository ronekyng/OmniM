import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { useDialogFocus } from './useDialogFocus';
import { usePaletteStore } from '../store/paletteStore';
import { t, hasMessage } from '../../shared/i18n';
import { notify } from '../../shared/toast';

// The command type + registry live in `app/commands.ts` (single source).
export type { PaletteCommand } from '../commands';
import type { PaletteCommand } from '../commands';
/** UI-SHL-12 / A11Y §3: keyboard command palette (Ctrl/Cmd+K).
 *  The open flag comes from `paletteStore` so toggling it never re-renders
 *  the workspace (PERFORMANCE §3.2). */
export function CommandPalette({ commands }: { commands: PaletteCommand[] }) {
  const open = usePaletteStore((s) => s.open);
  const onClose = useCallback(() => usePaletteStore.getState().setOpen(false), []);
  const [query, setQuery] = useState('');
  const [active, setActive] = useState(0);
  const dialogRef = useRef<HTMLDivElement | null>(null);
  const inputRef = useRef<HTMLInputElement | null>(null);
  useDialogFocus(open, dialogRef, inputRef, onClose);

  useEffect(() => {
    if (open) {
      setQuery('');
      setActive(0);
    }
  }, [open]);

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase();
    return commands.filter((c) => !q || c.title.toLowerCase().includes(q) || c.id.includes(q));
  }, [commands, query]);

  useEffect(() => {
    setActive(0);
  }, [query]);

  if (!open) return null;
  const optionId = (index: number) => `command-option-${index}`;
  const run = (command: PaletteCommand | undefined) => {
    if (!command || command.disabled) return;
    onClose();
    command.run();
  };

  return createPortal(
    <div className="confirm-overlay" role="presentation" onMouseDown={onClose}>
      <div
        ref={dialogRef}
        className="command-palette"
        role="dialog"
        aria-modal="true"
        aria-label={t('shell.palette.command_palette')}
        onMouseDown={(e) => e.stopPropagation()}
      >
        <input
          ref={inputRef}
          className="command-input"
          role="combobox"
          aria-expanded="true"
          aria-controls="command-list"
          aria-activedescendant={filtered.length ? optionId(active) : undefined}
          aria-autocomplete="list"
          aria-label={t('shell.palette.search_commands')}
          placeholder={t('shell.palette.type_a_command')}
          value={query}
          onChange={(e) => setQuery(e.target.value)}
          onKeyDown={(event) => {
            if (event.key === 'ArrowDown') {
              event.preventDefault();
              setActive((i) => Math.min(i + 1, filtered.length - 1));
            } else if (event.key === 'ArrowUp') {
              event.preventDefault();
              setActive((i) => Math.max(i - 1, 0));
            } else if (event.key === 'Enter') {
              event.preventDefault();
              run(filtered[active]);
            } else if (event.key === '?') {
              // TELEMETRY §7: explain the focused command, especially why a
              // disabled one cannot run.
              const command = filtered[active];
              if (command) {
                event.preventDefault();
                if (command.disabled && command.descriptionKey && hasMessage(command.descriptionKey)) {
                  notify.info(t(command.descriptionKey as never));
                } else {
                  notify.info(t('shell.help_command.generic', {
                    title: command.title,
                    scope: command.scope ?? 'Global',
                  }));
                }
              }
            }
          }}
        />
        <ul id="command-list" className="command-list" role="listbox" aria-label={t('shell.palette.commands')}>
          {filtered.map((command, index) => (
            <li
              key={command.id}
              id={optionId(index)}
              role="option"
              aria-selected={index === active}
              aria-disabled={command.disabled || undefined}
              className={`command-item${command.disabled ? ' disabled' : ''}`}
              onMouseEnter={() => setActive(index)}
              onMouseDown={(e) => e.preventDefault()}
              onClick={() => run(command)}
            >
              <span className="command-title">{command.titleKey && hasMessage(command.titleKey) ? t(command.titleKey as never) : command.title}</span>
              {command.scope && (
                <span className="command-scope">
                  {command.scopeKey && hasMessage(command.scopeKey) ? t(command.scopeKey as never) : command.scope}
                </span>
              )}
              {command.shortcut && <kbd className="command-shortcut">{command.shortcut}</kbd>}
            </li>
          ))}
          {filtered.length === 0 && <li className="command-empty">{t('shell.palette.empty')}</li>}
        </ul>
      </div>
    </div>,
    document.body,
  );
}
