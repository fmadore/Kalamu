// The system's dialogs (files to open or save, folders, yes/no questions), loaded the first time
// one is asked: outside the desktop app (a plain `npm run dev`, the tests) the plugin is never
// imported, and the window starts without it.

export const dialogPlugin = () => import('@tauri-apps/plugin-dialog');
