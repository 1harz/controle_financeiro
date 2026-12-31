import { Eye, EyeOff, Wallet } from 'lucide-react';
import { useState, type FormEvent } from 'react';
import { api } from '../api';
import { Field } from '../ui/fields';

export function Login({ onDone }: { onDone: () => Promise<void> }) {
  const [username, setUsername] = useState('');
  const [password, setPassword] = useState('');
  const [visible, setVisible] = useState(false);
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);

  const submit = async (event: FormEvent) => {
    event.preventDefault();
    setBusy(true);
    setError('');
    try {
      await api.post('/login', { username, password });
      await onDone();
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : 'Não foi possível entrar.');
      setBusy(false);
    }
  };

  return (
    <main className="login">
      <form className="login-card" onSubmit={submit}>
        <div className="brand"><Wallet size={22} aria-hidden />Financeiro</div>
        <Field label="Usuário" value={username} onChange={setUsername} autoComplete="username"
          autoCapitalize="none" autoFocus required />
        <div className="password">
          <Field label="Senha" value={password} onChange={setPassword} type={visible ? 'text' : 'password'}
            autoComplete="current-password" required />
          <button type="button" className="icon-button" onClick={() => setVisible(!visible)}
            aria-label={visible ? 'Esconder senha' : 'Mostrar senha'}>
            {visible ? <EyeOff size={17} /> : <Eye size={17} />}
          </button>
        </div>
        {error && <p className="form-error" role="alert">{error}</p>}
        <button type="submit" className="button primary" disabled={busy}>{busy ? 'Entrando…' : 'Entrar'}</button>
      </form>
    </main>
  );
}
