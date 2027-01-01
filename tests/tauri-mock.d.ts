// Globals the specs install in the page to mock the Tauri v2 bridge.
interface TauriEvent {
  payload?: unknown;
}

interface InvokeArgs {
  update?: Record<string, unknown>;
  action?: string;
}

interface Invocation {
  cmd: string;
  args: InvokeArgs;
}

interface Window {
  __TAURI__: {
    core: {
      invoke: (cmd: string, args?: InvokeArgs) => Promise<unknown>;
      convertFileSrc?: () => string;
    };
    event: {
      listen: (name: string, callback: (event: TauriEvent) => void) => Promise<() => void>;
    };
  };
  __dispatchTauri: (name: string, payload?: unknown) => void;
  __getInvocations: () => Invocation[];
  __getScheduledIntervals: () => number[];
  send: (name: string, payload: unknown) => void;
  calls: unknown[];
}
