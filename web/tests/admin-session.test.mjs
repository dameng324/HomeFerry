import assert from 'node:assert/strict';
import test from 'node:test';

test('restores the remembered login after loading the page again and clears it on expiry', async () => {
  const storage = new Map();
  const window = new EventTarget();
  window.localStorage = {
    getItem: key => storage.get(key) ?? null,
    setItem: (key, value) => storage.set(key, value),
    removeItem: key => storage.delete(key),
  };
  globalThis.window = window;

  const firstPage = await import('../src/admin-session.ts?first');
  const token = 'a'.repeat(43);
  firstPage.rememberLogin('admin', token);
  assert.deepEqual(JSON.parse([...storage.values()][0]), { user: 'admin', token });

  const reopenedPage = await import('../src/admin-session.ts?reopened');
  assert.deepEqual(reopenedPage.rememberedLogin(), { user: 'admin', token });
  reopenedPage.expireLogin('b'.repeat(43));
  assert.equal(reopenedPage.rememberedLogin()?.token, token);

  let expiredUser;
  window.addEventListener(reopenedPage.sessionExpired, event => { expiredUser = event.detail; });
  reopenedPage.expireLogin(token);
  assert.equal(expiredUser, 'admin');
  assert.equal(reopenedPage.rememberedLogin(), null);
  assert.equal(storage.size, 0);
});
