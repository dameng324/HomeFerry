const storageKey = 'homeferry.admin-login';
export const sessionExpired = 'homeferry:admin-session-expired';

type SavedLogin = { user: string; token: string };

function readSavedLogin(): SavedLogin | null {
  try {
    const saved = JSON.parse(window.localStorage.getItem(storageKey) ?? 'null');
    if (typeof saved?.user === 'string' && typeof saved?.token === 'string' && /^[\w-]{43}$/.test(saved.token)) {
      return { user: saved.user, token: saved.token };
    }
  } catch { /* A browser can disable local storage. */ }
  return null;
}

let savedLogin = readSavedLogin();

export function rememberedLogin(): SavedLogin | null {
  return savedLogin;
}

export function rememberLogin(user: string, token: string): void {
  savedLogin = { user, token };
  try { window.localStorage.setItem(storageKey, JSON.stringify(savedLogin)); }
  catch { /* Keep the login active for the current page. */ }
}

export function forgetLogin(): void {
  savedLogin = null;
  try { window.localStorage.removeItem(storageKey); }
  catch { /* The in-memory login is already cleared. */ }
}

export function expireLogin(token: string | undefined): void {
  if (rememberedLogin()?.token !== token) return;
  const user = rememberedLogin()?.user;
  forgetLogin();
  window.dispatchEvent(new CustomEvent(sessionExpired, { detail: user }));
}
