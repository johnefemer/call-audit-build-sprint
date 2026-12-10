import type { FormEvent } from 'react'

type LoginPageProps = {
  username: string
  password: string
  error: string
  onUsernameChange: (value: string) => void
  onPasswordChange: (value: string) => void
  onSubmit: (e: FormEvent) => void
}

export function LoginPage({
  username,
  password,
  error,
  onUsernameChange,
  onPasswordChange,
  onSubmit,
}: LoginPageProps) {
  return (
    <div className="login-shell">
      <section className="login-hero" aria-hidden="false">
        <div className="login-hero-inner">
          <p className="eyebrow">Tarango Net</p>
          <h1>Call Audit</h1>
          <p className="login-hero-lede">
            Quality oversight for care calls — review audits, evidence, and agent
            performance in one place.
          </p>
          <ul className="login-points">
            <li>Role-scoped call access</li>
            <li>Checklist evidence highlighting</li>
            <li>Pass-rate analytics by item, agent, and day</li>
          </ul>
        </div>
      </section>

      <section className="login-panel">
        <div className="login-card">
          <header className="login-card-head">
            <h2>Sign in</h2>
            <p className="lede">Use your supervisor or agent credentials.</p>
          </header>

          <form className="login-form" onSubmit={onSubmit}>
            <label>
              Username
              <input
                autoComplete="username"
                value={username}
                onChange={(e) => onUsernameChange(e.target.value)}
                placeholder="supervisor"
              />
            </label>
            <label>
              Password
              <input
                type="password"
                autoComplete="current-password"
                value={password}
                onChange={(e) => onPasswordChange(e.target.value)}
                placeholder="••••••••"
              />
            </label>
            {error && (
              <p className="error login-error" role="alert">
                {error}
              </p>
            )}
            <button type="submit" className="btn btn-primary login-submit">
              Sign in to workspace
            </button>
          </form>

          <p className="login-foot muted">
            Authorized Tarango Net staff only. Sessions are secured with bearer auth.
          </p>
        </div>
      </section>
    </div>
  )
}
