import { test, expect } from '@playwright/test';
import path from 'path';

for (const pending of [true, false]) {
  test(`usage notice pending=${pending}`, async ({ page }) => {
    await page.addInitScript((pending) => {
      const calls: string[] = [];
      window.calls = calls;
      window.__TAURI__ = {
        core: {
          invoke: (cmd: string) => {
            calls.push(cmd);
            return Promise.resolve(
              cmd === 'current_window_label'
                ? 'main'
                : cmd === 'get_settings'
                  ? { usage_notice_pending: pending }
                  : null,
            );
          },
        },
        event: { listen: () => Promise.resolve(() => {}) },
      };
    }, pending);
    await page.goto(`file://${path.resolve(__dirname, '..', 'dist', 'index.html')}`);
    if (pending) {
      await expect(page.locator('#usageNotice')).toBeVisible();
      await expect
        .poll(() =>
          page.evaluate(() => window.calls.filter((c) => c === 'ack_usage_notice').length),
        )
        .toBe(1);
    } else {
      await expect(page.locator('#usageNotice')).toBeHidden();
      await expect.poll(() => page.evaluate(() => window.calls)).toContain('get_settings');
      expect(await page.evaluate(() => window.calls)).not.toContain('ack_usage_notice');
    }
  });
}

test('bootstrap shows the default placeholder with mocked tauri settings', async ({ page }) => {
  const distPath = path.resolve(__dirname, '..', 'dist', 'index.html');

  await page.addInitScript(() => {
    const listeners: Record<string, Array<(event: { payload?: unknown }) => void>> = {};

    // Minimal __TAURI__ v2 mock to satisfy frontend bootstrap and image fallback calls.
    window.__TAURI__ = {
      core: {
        invoke: (cmd: string, _args: InvokeArgs = {}) => {
          if (cmd === 'current_window_label') {
            return Promise.resolve('main');
          }
          if (cmd === 'get_settings') {
            return Promise.resolve({
              aspect_lock: false,
              click_through: false,
              slideshow_enabled: false,
              slideshow_interval_ms: 5000,
              opacity_percent: 100,
              blur_enabled: false,
              blur_supported: false,
            });
          }
          if (cmd === 'previous_file' || cmd === 'next_file') {
            return Promise.resolve();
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
  });

  await page.goto(`file://${distPath}`);

  await expect(page.locator('#fileInfo')).toHaveText('No file selected');
  await expect(page.locator('#status')).toHaveText('Idle');
  await expect(page.locator('#placeholderTitle')).toHaveText('No image loaded');
  await expect(page.locator('#imageContainer')).toHaveClass(/placeholder/);
  await expect(page.locator('#controls')).toBeHidden();
});

test('active-file-changed renders the selected image with mocked tauri', async ({ page }) => {
  const distPath = path.resolve(__dirname, '..', 'dist', 'index.html');
  const mockPath = '/tmp/icon.png';
  const pixelDataUrl =
    'data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAusB9sYpWJ0AAAAASUVORK5CYII=';

  await page.addInitScript(
    ({ pixelDataUrl }) => {
      const listeners: Record<string, Array<(event: { payload?: unknown }) => void>> = {};

      window.__TAURI__ = {
        core: {
          invoke: (cmd: string, _args: InvokeArgs = {}) => {
            if (cmd === 'current_window_label') {
              return Promise.resolve('main');
            }
            if (cmd === 'get_settings') {
              return Promise.resolve({
                aspect_lock: false,
                click_through: false,
                slideshow_enabled: false,
                slideshow_interval_ms: 5000,
                opacity_percent: 100,
                blur_enabled: false,
                blur_supported: false,
              });
            }
            if (cmd === 'load_image_data') {
              return Promise.resolve(pixelDataUrl);
            }
            if (cmd === 'previous_file' || cmd === 'next_file') {
              return Promise.resolve();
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
    },
    { pixelDataUrl },
  );

  await page.goto(`file://${distPath}`);
  await page.evaluate((mockPath) => {
    window.__dispatchTauri('active-file-changed:main', {
      path: mockPath,
      index: 0,
      total: 1,
    });
  }, mockPath);

  await expect(page.locator('#fileInfo')).toHaveText('icon.png');
  await expect(page.locator('#status')).toHaveText('Single image');
  await expect(page.locator('#imageContainer')).not.toHaveClass(/placeholder/);
  await expect(page.locator('#controls')).toBeHidden();
});

test('legacy file-selected payload does not clobber multi-image state', async ({ page }) => {
  const distPath = path.resolve(__dirname, '..', 'dist', 'index.html');
  const mockPath = '/tmp/icon.png';
  const pixelDataUrl =
    'data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAusB9sYpWJ0AAAAASUVORK5CYII=';

  await page.addInitScript(
    ({ pixelDataUrl }) => {
      const listeners: Record<string, Array<(event: { payload?: unknown }) => void>> = {};

      window.__TAURI__ = {
        core: {
          invoke: (cmd: string, _args: InvokeArgs = {}) => {
            if (cmd === 'current_window_label') {
              return Promise.resolve('main');
            }
            if (cmd === 'get_settings') {
              return Promise.resolve({
                aspect_lock: false,
                click_through: false,
                slideshow_enabled: false,
                slideshow_interval_ms: 5000,
                opacity_percent: 100,
                blur_enabled: false,
                blur_supported: false,
              });
            }
            if (cmd === 'load_image_data') {
              return Promise.resolve(pixelDataUrl);
            }
            if (cmd === 'previous_file' || cmd === 'next_file') {
              return Promise.resolve();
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
    },
    { pixelDataUrl },
  );

  await page.goto(`file://${distPath}`);
  await page.evaluate((mockPath) => {
    window.__dispatchTauri('active-file-changed:main', {
      path: mockPath,
      index: 0,
      total: 2,
    });
    window.__dispatchTauri('file-selected:main', { path: mockPath });
  }, mockPath);

  await expect(page.locator('#status')).toHaveText('File 1 of 2');
  await expect(page.locator('#controls')).toBeVisible();
  await expect(page.locator('#slideshowBtn')).toBeVisible();
});

test('settings-changed uses the persisted slideshow interval when slideshow is enabled', async ({
  page,
}) => {
  const distPath = path.resolve(__dirname, '..', 'dist', 'index.html');
  const mockPath = '/tmp/icon.png';
  const pixelDataUrl =
    'data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAusB9sYpWJ0AAAAASUVORK5CYII=';

  await page.addInitScript(
    ({ pixelDataUrl }) => {
      const listeners: Record<string, Array<(event: { payload?: unknown }) => void>> = {};
      const scheduledIntervals: number[] = [];

      const originalClearInterval = window.clearInterval.bind(window);
      window.setInterval = ((handler: TimerHandler, timeout?: number, ...args: unknown[]) => {
        scheduledIntervals.push(Number(timeout) || 0);
        return window.setTimeout(handler, timeout, ...args);
      }) as typeof window.setInterval;
      window.clearInterval = ((id: number) => {
        originalClearInterval(id);
      }) as typeof window.clearInterval;

      window.__TAURI__ = {
        core: {
          invoke: (cmd: string, _args: InvokeArgs = {}) => {
            if (cmd === 'current_window_label') {
              return Promise.resolve('main');
            }
            if (cmd === 'get_settings') {
              return Promise.resolve({
                aspect_lock: false,
                click_through: false,
                slideshow_enabled: false,
                slideshow_interval_ms: 5000,
                opacity_percent: 100,
                blur_enabled: false,
                blur_supported: false,
              });
            }
            if (cmd === 'load_image_data') {
              return Promise.resolve(pixelDataUrl);
            }
            if (cmd === 'previous_file' || cmd === 'next_file') {
              return Promise.resolve();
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

      window.__getScheduledIntervals = () => scheduledIntervals;
    },
    { pixelDataUrl },
  );

  await page.goto(`file://${distPath}`);
  await page.evaluate((mockPath) => {
    window.__dispatchTauri('active-file-changed:main', {
      path: mockPath,
      index: 0,
      total: 2,
    });
    window.__dispatchTauri('settings-changed', {
      slideshow_enabled: true,
      slideshow_interval_ms: 10000,
    });
  }, mockPath);

  await expect(page.locator('#status')).toHaveText('File 1 of 2');
  await expect(page.locator('#slideshowBtn')).toHaveText('Slideshow: On');

  const scheduledIntervals = await page.evaluate(() => {
    return window.__getScheduledIntervals();
  });

  expect(scheduledIntervals).toContain(10000);
});

test('active-file-changed renders a missing-file state when the image is gone', async ({
  page,
}) => {
  const distPath = path.resolve(__dirname, '..', 'dist', 'index.html');
  const missingPath = '/tmp/missing-shot.png';

  await page.addInitScript(() => {
    const listeners: Record<string, Array<(event: { payload?: unknown }) => void>> = {};

    window.__TAURI__ = {
      core: {
        invoke: (cmd: string, _args: InvokeArgs = {}) => {
          if (cmd === 'current_window_label') {
            return Promise.resolve('main');
          }
          if (cmd === 'get_settings') {
            return Promise.resolve({
              aspect_lock: false,
              click_through: false,
              slideshow_enabled: false,
              slideshow_interval_ms: 5000,
              opacity_percent: 100,
              blur_enabled: false,
              blur_supported: false,
            });
          }
          if (cmd === 'load_image_data') {
            return Promise.reject('file does not exist');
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
  });

  await page.goto(`file://${distPath}`);
  await page.evaluate((missingPath) => {
    window.__dispatchTauri('active-file-changed:main', {
      path: missingPath,
      index: 0,
      total: 1,
    });
  }, missingPath);

  await expect(page.locator('#imageContainer')).toHaveClass(/placeholder/);
  await expect(page.locator('#fileInfo')).toHaveText('missing-shot.png');
  await expect(page.locator('#status')).toHaveText('Missing file');
  await expect(page.locator('#placeholderTitle')).toHaveText('Image not found');
  await expect(page.locator('#placeholderAction')).toContainText('choose it again');
});

test('active-file-changed renders a load-failed state when the image payload is unreadable', async ({
  page,
}) => {
  const distPath = path.resolve(__dirname, '..', 'dist', 'index.html');
  const brokenPath = '/tmp/broken-shot.png';

  await page.addInitScript(() => {
    const listeners: Record<string, Array<(event: { payload?: unknown }) => void>> = {};

    window.__TAURI__ = {
      core: {
        invoke: (cmd: string, _args: InvokeArgs = {}) => {
          if (cmd === 'current_window_label') {
            return Promise.resolve('main');
          }
          if (cmd === 'get_settings') {
            return Promise.resolve({
              aspect_lock: false,
              click_through: false,
              slideshow_enabled: false,
              slideshow_interval_ms: 5000,
              opacity_percent: 100,
              blur_enabled: false,
              blur_supported: false,
            });
          }
          if (cmd === 'load_image_data') {
            return Promise.resolve('data:image/png;base64,not-valid-image-data');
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
  });

  await page.goto(`file://${distPath}`);
  await page.evaluate((brokenPath) => {
    window.__dispatchTauri('active-file-changed:main', {
      path: brokenPath,
      index: 0,
      total: 1,
    });
  }, brokenPath);

  await expect(page.locator('#imageContainer')).toHaveClass(/placeholder/);
  await expect(page.locator('#fileInfo')).toHaveText('broken-shot.png');
  await expect(page.locator('#status')).toHaveText('Load failed');
  await expect(page.locator('#placeholderTitle')).toHaveText('Could not open image');
  await expect(page.locator('#placeholderAction')).toContainText('choose a different file');
});

test('wait-until-done reminder actions do not dismiss on media click', async ({ page }) => {
  await page.addInitScript(() => {
    const calls: Invocation[] = [];
    window.calls = calls;
    window.__TAURI__ = {
      core: {
        invoke: (cmd: string, args: InvokeArgs = {}) => {
          calls.push({ cmd, args });
          return Promise.resolve(
            cmd === 'current_window_label'
              ? 'reminder'
              : cmd === 'get_settings'
                ? { reminder_require_done: true }
                : null,
          );
        },
      },
      event: { listen: () => Promise.resolve(() => {}) },
    };
  });
  await page.goto(`file://${path.resolve(__dirname, '..', 'dist', 'index.html')}`);
  for (const id of ['reminderDone', 'reminderSkip', 'reminderHide'])
    await expect(page.locator(`#${id}`)).toBeVisible();
  await page.locator('body').click({ position: { x: 5, y: 5 } });
  expect(await page.evaluate(() => window.calls)).not.toContainEqual(
    expect.objectContaining({ cmd: 'dismiss_reminder' }),
  );
  await page.locator('#reminderDone').click();
  await page.keyboard.press('Escape');
  await expect
    .poll(() => page.evaluate(() => window.calls))
    .toEqual(
      expect.arrayContaining([
        { cmd: 'reminder_action', args: { action: 'done' } },
        { cmd: 'reminder_action', args: { action: 'hide' } },
      ]),
    );
});

test('reminder media renders video and dismisses on click', async ({ page }) => {
  await page.addInitScript(() => {
    const listeners: Record<string, (event: TauriEvent) => void> = {};
    const calls: string[] = [];
    window.__TAURI__ = {
      core: {
        invoke: (cmd: string) => {
          calls.push(cmd);
          return Promise.resolve(cmd === 'current_window_label' ? 'reminder' : null);
        },
        convertFileSrc: () => 'data:video/mp4;base64,AAAA',
      },
      event: {
        listen: (name: string, callback: (event: TauriEvent) => void) => {
          listeners[name] = callback;
          return Promise.resolve(() => {});
        },
      },
    };
    window.send = (name: string, payload: unknown) => listeners[name]?.({ payload });
    window.calls = calls;
  });
  await page.goto(`file://${path.resolve(__dirname, '..', 'dist', 'index.html')}`);
  await expect(page.locator('body')).toHaveClass(/reminder-mode/);
  await expect(page.locator('.hud')).toBeHidden();
  for (const id of ['reminderDone', 'reminderSkip', 'reminderHide'])
    await expect(page.locator(`#${id}`)).toBeHidden();
  await expect(page.locator('[data-tauri-drag-region]')).toHaveCount(0);
  await page.evaluate(() =>
    window.send('active-file-changed:reminder', {
      path: '/exercise.mp4',
      index: 0,
      total: 1,
    }),
  );
  await expect(page.locator('#video')).toBeVisible();
  await expect(page.locator('#video')).toHaveAttribute('src', /.+/);
  await expect(page.locator('#image')).toBeHidden();
  await page.evaluate(() => window.send('reminder-hidden', null));
  await expect(page.locator('#video')).not.toHaveAttribute('src');
  await page.evaluate(() =>
    window.send('active-file-changed:reminder', {
      path: '/exercise.webm',
      index: 0,
      total: 1,
    }),
  );
  await expect(page.locator('#video')).toBeVisible();
  await expect(page.locator('#video')).toHaveAttribute('src', /.+/);
  await page.locator('body').click({ position: { x: 5, y: 5 } });
  await expect.poll(() => page.evaluate(() => window.calls)).toContain('dismiss_reminder');
});
