import type { NavTarget, Role } from '../types'
import { NavIcon } from './NavIcon'

type SidebarProps = {
  role: Role | ''
  active: NavTarget
  onNavigate: (next: NavTarget) => void
  onLogout: () => void
}

export function Sidebar({ role, active, onNavigate, onLogout }: SidebarProps) {
  return (
    <aside className="sidebar">
      <div className="sidebar-brand">
        <p className="eyebrow">Tarango Net</p>
        <h1>Call Audit</h1>
      </div>

      <nav className="sidebar-nav" aria-label="Primary">
        <button
          type="button"
          className={`nav-item${active === 'list' ? ' active' : ''}`}
          onClick={() => onNavigate('list')}
        >
          <NavIcon name="calls" />
          <span>Calls</span>
        </button>
        <button
          type="button"
          className={`nav-item${active === 'upload' ? ' active' : ''}`}
          onClick={() => onNavigate('upload')}
        >
          <NavIcon name="upload" />
          <span>Upload</span>
        </button>
        <button
          type="button"
          className={`nav-item${active === 'review' ? ' active' : ''}`}
          onClick={() => onNavigate('review')}
        >
          <NavIcon name="review" />
          <span>Review</span>
        </button>
        <button
          type="button"
          className={`nav-item${active === 'dashboard' ? ' active' : ''}`}
          onClick={() => onNavigate('dashboard')}
        >
          <NavIcon name="dashboard" />
          <span>Dashboard</span>
        </button>
      </nav>

      <div className="sidebar-footer">
        <span className="role">{role || 'unknown'}</span>
        <button type="button" className="ghost sidebar-signout" onClick={onLogout}>
          <NavIcon name="signout" />
          <span>Sign out</span>
        </button>
      </div>
    </aside>
  )
}
