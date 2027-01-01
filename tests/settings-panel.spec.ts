import { test, expect } from '@playwright/test';
import path from 'path';

test('opens settings and persists updated preferences with mocked tauri', async ({ page }) => {
  const distPath = path.resolve(__dirname, '..', 'dist', 'settings.html');

  await page.addInitScript(() => {
    const listeners: Record<string, Array<(event: { payload?: unknown }) => void>> = {};
    const invocations: Array<{ cmd: string; args: InvokeArgs }> = [];
    let currentSettings = {
      aspect_lock: false,
      click_through: false,
      slideshow_enabled: false,
      slideshow_interval_ms: 5000,
      opacity_percent: 80,
      blur_enabled: false,
      blur_supported: false,
    };

    window.__TAURI__ = {
      core: {
        invoke: (cmd: string, args: InvokeArgs = {}) => {
          invocations.push({ cmd, args });
          if (cmd === 'current_window_label') {
            return Promise.resolve('settings');
          }
          if (cmd === 'get_settings') {
            return Promise.resolve(currentSettings);
          }
          if (cmd === 'set_settings') {
            currentSettings = { ...currentSettings, ...(args.update || {}) };
            return Promise.resolve(currentSettings);
          }
          if (cmd === 'load_image_data') {
            return Promise.resolve(
              'data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAusB9sYpWJ0AAAAASUVORK5CYII=',
            );
          }
          return Promise.resolve(null);
        },
        convertFileSrc: () => 'file:///definitely-missing.png',
      },
      event: {
        listen: (name: string, callback: (event: { payload?: unknown }) => void) => {
          listeners[name] ||= [];
          listeners[name].push(callback);
          return Promise.resolve(() => {});
        },
      },
    };

    window.__dispatchTauri = (name: string, payload?: unknown) => {
      (listeners[name] || []).forEach((callback) => {
        callback({ payload });
      });
    };

    window.__getInvocations = () => invocations;
  });

  await page.goto(`file://${distPath}`);

  await expect(page.locator('#settingsTitle')).toHaveText('Settings');
  await expect(page.locator('#settingsOpacityValue')).toHaveText('80%');

  await page.locator('#settingsAspectLock').check({ force: true });
  await page.selectOption('#settingsSlideshowInterval', '10000');

  const invocations = await page.evaluate(() => {
    return window.__getInvocations();
  });

  expect(invocations).toEqual(
    expect.arrayContaining([
      expect.objectContaining({
        cmd: 'set_settings',
        args: { update: { aspect_lock: true } },
      }),
      expect.objectContaining({
        cmd: 'set_settings',
        args: { update: { slideshow_interval_ms: 10000 } },
      }),
    ]),
  );
});

test('usage statistics can be disabled', async ({ page }) => {
  await page.addInitScript(() => {
    const calls: Invocation[] = [];
    window.calls = calls;
    window.__TAURI__ = {
      core: {
        invoke: (cmd: string, args: InvokeArgs = {}) => {
          calls.push({ cmd, args });
          return Promise.resolve(
            cmd === 'get_settings' ? { usage_stats_enabled: true } : { usage_stats_enabled: false },
          );
        },
      },
      event: { listen: () => Promise.resolve(() => {}) },
    };
  });
  await page.goto(`file://${path.resolve(__dirname, '..', 'dist', 'settings.html')}`);
  await expect(page.locator('#settingsUsageStats')).toBeChecked();
  await page.locator('#settingsUsageStats').uncheck({ force: true });
  await expect
    .poll(() => page.evaluate(() => window.calls))
    .toContainEqual({ cmd: 'set_settings', args: { update: { usage_stats_enabled: false } } });
});

test('wait until done toggle persists', async ({ page }) => {
  await page.addInitScript(() => {
    const calls: Invocation[] = [];
    window.calls = calls;
    window.__TAURI__ = {
      core: {
        invoke: (cmd: string, args: InvokeArgs = {}) => {
          calls.push({ cmd, args });
          return Promise.resolve(
            cmd === 'get_settings' ? { reminder_require_done: false } : args.update,
          );
        },
      },
      event: { listen: () => Promise.resolve(() => {}) },
    };
  });
  await page.goto(`file://${path.resolve(__dirname, '..', 'dist', 'settings.html')}`);
  await page.locator('[data-tab-target="reminder"]').click();
  await page.locator('#settingsReminderRequireDone').check({ force: true });
  await expect
    .poll(() => page.evaluate(() => window.calls))
    .toContainEqual({ cmd: 'set_settings', args: { update: { reminder_require_done: true } } });
});

test('show for is disabled while wait until done is on', async ({ page }) => {
  await page.addInitScript(() => {
    window.__TAURI__ = {
      core: {
        invoke: (cmd: string, args: InvokeArgs = {}) =>
          Promise.resolve(
            cmd === 'get_settings'
              ? {
                  reminder_folder: '/exercises',
                  reminder_require_done: true,
                  reminder_display_s: 60,
                }
              : args.update,
          ),
      },
      event: { listen: () => Promise.resolve(() => {}) },
    };
  });
  await page.goto(`file://${path.resolve(__dirname, '..', 'dist', 'settings.html')}`);
  await page.locator('[data-tab-target="reminder"]').click();
  await expect(page.locator('#settingsReminderDisplay')).toBeDisabled();
  await expect(page.locator('#settingsReminderDisplayHelp')).toHaveText(
    'Not used: with Wait until done, a reminder stays until you answer it.',
  );
});

test('reminder settings show folder, persist interval and choose a folder', async ({ page }) => {
  await page.addInitScript(() => {
    const calls: Invocation[] = [];
    const settings = {
      reminder_folder: '/exercises',
      reminder_file_count: 13,
      reminder_next_file: 'jifa_4.gif',
      reminder_interval_min: 30,
      reminder_display_s: 60,
    };
    window.__TAURI__ = {
      core: {
        invoke: (cmd: string, args: InvokeArgs = {}) => {
          calls.push({ cmd, args });
          return Promise.resolve(
            cmd === 'get_settings' || cmd === 'choose_reminder_folder'
              ? settings
              : { ...settings, ...(args.update || {}) },
          );
        },
      },
      event: { listen: () => Promise.resolve(() => {}) },
    };
    window.calls = calls;
  });
  await page.goto(`file://${path.resolve(__dirname, '..', 'dist', 'settings.html')}`);
  await page.locator('[data-tab-target="reminder"]').click();
  await expect(page.locator('#settingsReminderFolder')).toHaveText('/exercises');
  await expect(page.locator('#settingsReminderSummary')).toHaveText('13 files · next: jifa_4.gif');
  await page.locator('#settingsReminderInterval').fill('1');
  await page.locator('#settingsReminderInterval').dispatchEvent('change');
  await page.locator('#settingsReminderChoose').click();
  await expect
    .poll(() => page.evaluate(() => window.calls))
    .toEqual(
      expect.arrayContaining([
        { cmd: 'set_settings', args: { update: { reminder_interval_min: 1 } } },
        { cmd: 'choose_reminder_folder', args: {} },
      ]),
    );
});
