import type { View } from '../types'
import { NavIcon } from './NavIcon'

type TopbarProps = {
  title: string
  view: View
  callCount: number
  showBack: boolean
  onOpenMenu: () => void
  onBack: () => void
}

export function Topbar({
  title,
  view,
  callCount,
  showBack,
  onOpenMenu,
  onBack,
}: TopbarProps) {
  return (
    <header className="admin-topbar">
      <button
        type="button"
        className="ghost menu-toggle"
        aria-label="Open menu"
        onClick={onOpenMenu}
      >
        <NavIcon name="menu" />
        <span>Menu</span>
      </button>
      <div className="admin-topbar-title">
        <h2>{title}</h2>
        {view === 'detail' && showBack && (
          <button type="button" className="ghost back-link" onClick={onBack}>
            Back to calls
          </button>
        )}
      </div>
      <span className="topbar-meta muted">{callCount} calls loaded</span>
    </header>
  )
}
