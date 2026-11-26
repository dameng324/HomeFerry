import { useEffect, useState, type FormEvent, type ReactNode } from 'react';
import { api, explain, HttpError } from './api';
import { forgetLogin, rememberedLogin, rememberLogin, sessionExpired } from './admin-session';

type Gate = 'checking' | 'login' | 'local' | 'admin' | 'unavailable';

export function LoginGate({ children }: { children: (signOut?: () => void) => ReactNode }) {
  const [gate, setGate] = useState<Gate>('checking');
  const [user, setUser] = useState(() => rememberedLogin()?.user ?? '');
  const [password, setPassword] = useState('');
  const [pending, setPending] = useState(false);
  const [error, setError] = useState('');

  useEffect(() => {
    function expired(event: Event) {
      const previousUser = (event as CustomEvent<string | undefined>).detail;
      if (previousUser !== undefined) setUser(previousUser);
      setGate('login');
    }
    window.addEventListener(sessionExpired, expired);
    return () => window.removeEventListener(sessionExpired, expired);
  }, []);

  useEffect(() => {
    if (gate !== 'checking') return;
    let active = true;
    void api.management().then(status => {
      if (!active) return;
      if (!status.requires_login) forgetLogin();
      setGate(status.requires_login ? 'admin' : 'local');
    }).catch(cause => {
      if (!active) return;
      if (cause instanceof HttpError && cause.status === 401) {
        setGate('login');
      } else {
        setError(explain(cause));
        setGate('unavailable');
      }
    });
    return () => { active = false; };
  }, [gate]);

  async function signIn(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    setPending(true);
    setError('');
    try {
      const { token } = await api.login(user, password);
      rememberLogin(user, token);
      setGate('admin');
    } catch (cause) {
      setError(cause instanceof HttpError && cause.status === 401 ? '用户名或密码不正确。' : explain(cause));
    } finally {
      setPassword('');
      setPending(false);
    }
  }

  function signOut() {
    const request = api.logout();
    forgetLogin();
    setGate('login');
    void request.catch(cause => {
      if (!(cause instanceof HttpError && cause.status === 401)) setError(explain(cause));
    });
  }

  if (gate === 'local' || gate === 'admin') return children(gate === 'admin' ? signOut : undefined);
  return <main className="welcome">
    <section className="panel welcome-panel" aria-labelledby="welcome-title">
      <h1 id="welcome-title">欢迎使用 HomeFerry</h1>
      {gate === 'checking' && <p role="status">正在连接…</p>}
      {error && <p className="welcome-error" role="alert">{error}</p>}
      {gate === 'unavailable' && <button type="button" className="button secondary" onClick={() => {
        setError(''); setGate('checking');
      }}>重试</button>}
      {gate === 'login' && <form method="post" onSubmit={event => void signIn(event)}>
        <label htmlFor="admin-user">用户名</label>
        <input id="admin-user" name="username" autoComplete="username" maxLength={64} required
          value={user} disabled={pending} onChange={event => setUser(event.target.value)} />
        <label htmlFor="admin-password">密码</label>
        <input id="admin-password" name="password" type="password" autoComplete="current-password" maxLength={256} required
          value={password} disabled={pending} onChange={event => setPassword(event.target.value)} />
        <button type="submit" className="button primary" disabled={pending}>{pending ? '正在登录…' : '登录'}</button>
      </form>}
    </section>
  </main>;
}
