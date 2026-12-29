import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { WhatsNew, LAST_SEEN_VERSION_KEY } from './WhatsNew';
import { changesSince, releaseNotes } from './releaseNotes';
import packageInfo from '../../../package.json';
import { App } from '../../App';
import { createReviewBatchBridge } from '../../lib/inMemoryBridge';
import { openDetails } from '../queue/gridTesting';

beforeEach(() => {
  HTMLDialogElement.prototype.showModal = function () { this.setAttribute('open', ''); };
  HTMLDialogElement.prototype.close = function () { this.removeAttribute('open'); };
});

describe('update summary', () => {
  it('ships plain-language notes for the installed release version', () => {
    expect(releaseNotes.find((release) => release.version === packageInfo.version)?.changes.length).toBeGreaterThan(0);
  });

  it('does not let review shortcuts act on documents behind the summary', async () => {
    const base = createReviewBatchBridge();
    const bridge = { ...base, approve: vi.fn(base.approve), keepOriginal: vi.fn(base.keepOriginal), remove: vi.fn(base.remove) };
    render(<App bridge={bridge} />);
    await openDetails();
    render(<WhatsNew getVersion={async () => '0.1.0-alpha.16'} />);
    const proceed = await screen.findByRole('button', { name: 'Continue' });
    for (const key of ['j', 'k', 'F2', 'Delete', '/']) {
      fireEvent.keyDown(proceed, { key });
      expect(screen.getByRole('complementary', { name: 'Review item' })).toHaveTextContent('Scan 0101.pdf');
      expect(screen.queryByRole('alertdialog')).not.toBeInTheDocument();
    }
    fireEvent.keyDown(proceed, { key: 'Enter', ctrlKey: true });
    fireEvent.keyDown(proceed, { key: 'k', code: 'KeyK', altKey: true });
    fireEvent.keyDown(proceed, { key: 'n', code: 'KeyN', altKey: true });
    expect(bridge.approve).not.toHaveBeenCalled();
    expect(bridge.keepOriginal).not.toHaveBeenCalled();
    expect(bridge.remove).not.toHaveBeenCalled();
    expect(screen.getByRole('complementary', { name: 'Review item' })).toHaveTextContent('Scan 0101.pdf');
    expect(screen.queryByRole('alertdialog')).not.toBeInTheDocument();
  });

  it('shows the new changes after upgrading and remembers dismissal across launches', async () => {
    localStorage.setItem(LAST_SEEN_VERSION_KEY, '0.1.0-alpha.15');
    const getVersion = async () => '0.1.0-alpha.16';
    const view = render(<WhatsNew getVersion={getVersion} />);
    expect(await screen.findByRole('dialog', { name: 'What’s new in ATLAS' })).toBeVisible();
    expect(screen.getByText(/Status now comes first/)).toBeVisible();
    expect(localStorage.getItem(LAST_SEEN_VERSION_KEY)).toBe('0.1.0-alpha.15');
    fireEvent.click(screen.getByRole('button', { name: 'Continue' }));
    expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
    view.unmount();
    render(<WhatsNew getVersion={getVersion} />);
    await waitFor(() => expect(localStorage.getItem(LAST_SEEN_VERSION_KEY)).toBe('0.1.0-alpha.16'));
    expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
  });

  it('introduces the current changes when an older installation has no saved version', async () => {
    render(<WhatsNew getVersion={async () => '0.1.0-alpha.16'} />);
    const dialog = await screen.findByRole('dialog');
    fireEvent(dialog, new Event('cancel', { bubbles: true, cancelable: true }));
    expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
    expect(localStorage.getItem(LAST_SEEN_VERSION_KEY)).toBe('0.1.0-alpha.16');
  });

  it('does not announce a downgrade or overwrite the last acknowledged release', async () => {
    localStorage.setItem(LAST_SEEN_VERSION_KEY, '0.1.0-alpha.17');
    const getVersion = vi.fn(async () => '0.1.0-alpha.16');
    render(<WhatsNew getVersion={getVersion} />);
    await waitFor(() => expect(getVersion).toHaveBeenCalledOnce());
    expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
    expect(localStorage.getItem(LAST_SEEN_VERSION_KEY)).toBe('0.1.0-alpha.17');
  });

  it('leaves the version unacknowledged if loading the installed version fails', async () => {
    render(<WhatsNew getVersion={async () => { throw new Error('unavailable'); }} />);
    await Promise.resolve();
    expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
    expect(localStorage.getItem(LAST_SEEN_VERSION_KEY)).toBeNull();
  });

  it('can still be dismissed if persistence is unavailable', async () => {
    const persist = vi.spyOn(Storage.prototype, 'setItem').mockImplementation(() => { throw new Error('full'); });
    try {
      render(<WhatsNew getVersion={async () => '0.1.0-alpha.16'} />);
      fireEvent.click(await screen.findByRole('button', { name: 'Continue' }));
      expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
    } finally {
      persist.mockRestore();
    }
  });

  // The next release's notes are written before its version is: they must
  // not be shown by the build that is installed now, and must be what an
  // update to that release shows.
  it('keeps a later release\'s notes for the update that installs it', () => {
    const later = releaseNotes.filter((release) => changesSince(packageInfo.version, release.version).length > 0 && release.version !== packageInfo.version);
    const shownNow = [...changesSince(undefined, packageInfo.version), ...changesSince('0.1.0-alpha.1', packageInfo.version)];
    for (const release of later) {
      for (const change of release.changes) expect(shownNow).not.toContain(change);
      expect(changesSince(packageInfo.version, release.version)).toEqual(expect.arrayContaining([...release.changes]));
    }
    // Newest first in the file, oldest first in the summary of several.
    const alpha22 = releaseNotes.find((release) => release.version === '0.1.0-alpha.22')!;
    const alpha21 = releaseNotes.find((release) => release.version === '0.1.0-alpha.21')!;
    const alpha20 = releaseNotes.find((release) => release.version === '0.1.0-alpha.20')!;
    const alpha19 = releaseNotes.find((release) => release.version === '0.1.0-alpha.19')!;
    const alpha18 = releaseNotes.find((release) => release.version === '0.1.0-alpha.18')!;
    const alpha17 = releaseNotes.find((release) => release.version === '0.1.0-alpha.17')!;
    const alpha16 = releaseNotes.find((release) => release.version === '0.1.0-alpha.16')!;
    expect(releaseNotes.indexOf(alpha22)).toBeLessThan(releaseNotes.indexOf(alpha21));
    expect(releaseNotes.indexOf(alpha21)).toBeLessThan(releaseNotes.indexOf(alpha20));
    expect(releaseNotes.indexOf(alpha20)).toBeLessThan(releaseNotes.indexOf(alpha19));
    expect(releaseNotes.indexOf(alpha19)).toBeLessThan(releaseNotes.indexOf(alpha18));
    expect(releaseNotes.indexOf(alpha18)).toBeLessThan(releaseNotes.indexOf(alpha17));
    expect(releaseNotes.indexOf(alpha17)).toBeLessThan(releaseNotes.indexOf(alpha16));
    expect(changesSince('0.1.0-alpha.21', '0.1.0-alpha.22')).toEqual([...alpha22.changes]);
    expect(changesSince('0.1.0-alpha.20', '0.1.0-alpha.21')).toEqual([...alpha21.changes]);
    expect(changesSince('0.1.0-alpha.19', '0.1.0-alpha.20')).toEqual([...alpha20.changes]);
    expect(changesSince('0.1.0-alpha.18', '0.1.0-alpha.20')).toEqual([...alpha19.changes, ...alpha20.changes]);
    expect(changesSince('0.1.0-alpha.18', '0.1.0-alpha.19')).toEqual([...alpha19.changes]);
    expect(changesSince('0.1.0-alpha.17', '0.1.0-alpha.19')).toEqual([...alpha18.changes, ...alpha19.changes]);
    expect(changesSince('0.1.0-alpha.16', '0.1.0-alpha.18')).toEqual([...alpha17.changes, ...alpha18.changes]);
  });

  it('includes skipped releases and compares alpha numbers numerically', () => {
    const notes = [
      { version: '0.1.0-alpha.9', changes: ['Old'] },
      { version: '0.1.0-alpha.10', changes: ['First improvement'] },
      { version: '0.1.0-alpha.11', changes: ['Second improvement'] },
    ];
    expect(changesSince('0.1.0-alpha.9', '0.1.0-alpha.11', notes)).toEqual(['First improvement', 'Second improvement']);
    expect(changesSince(undefined, '0.1.0-alpha.11', notes)).toEqual(['Second improvement']);
    expect(changesSince('0.1.0-alpha.11', '0.1.0', [...notes, { version: '0.1.0', changes: ['Stable'] }])).toEqual(['Stable']);
  });
});
