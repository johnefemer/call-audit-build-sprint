import { useEffect, useMemo, useState } from 'react'
import type { FormEvent } from 'react'
import './App.css'
import {
  fetchAnalytics,
  fetchCallDetail,
  fetchCalls,
  loginRequest,
  uploadCalls,
} from './api'
import { CallDetailView } from './components/CallDetailView'
import { CallsTable } from './components/CallsTable'
import { Dashboard } from './components/Dashboard'
import { LoginPage } from './components/LoginPage'
import { Sidebar } from './components/Sidebar'
import { Topbar } from './components/Topbar'
import { UploadForm } from './components/UploadForm'
import type { Analytics, CallDetail, CallSummary, NavTarget, Role, View } from './types'
import type { UploadResult } from './api'
import { buildDashboardStats } from './utils/analytics'

export default function App() {
  const [token, setToken] = useState(() => localStorage.getItem('token') || '')
  const [role, setRole] = useState<Role | ''>(
    () => (localStorage.getItem('role') as Role) || '',
  )
  const [view, setView] = useState<View>('list')
  const [calls, setCalls] = useState<CallSummary[]>([])
  const [selected, setSelected] = useState<CallDetail | null>(null)
  const [analytics, setAnalytics] = useState<Analytics | null>(null)
  const [analyticsLoading, setAnalyticsLoading] = useState(false)
  const [error, setError] = useState('')
  const [username, setUsername] = useState('supervisor')
  const [password, setPassword] = useState('supervisor')
  const [uploadText, setUploadText] = useState('')
  const [uploadNotice, setUploadNotice] = useState('')
  const [highlight, setHighlight] = useState<number[]>([])
  const [sidebarOpen, setSidebarOpen] = useState(false)

  const navActive: NavTarget = view === 'detail' ? 'list' : view

  const pageTitle =
    view === 'list'
      ? 'Calls'
      : view === 'detail'
        ? 'Call detail'
      : view === 'upload'
        ? 'Upload'
        : view === 'review'
          ? 'Review queue'
          : 'Analytics'

  async function login(e: FormEvent) {
    e.preventDefault()
    setError('')
    try {
      const data = await loginRequest(username, password)
      localStorage.setItem('token', data.token)
      localStorage.setItem('role', data.role)
      setToken(data.token)
      setRole(data.role)
    } catch {
      setError('Login failed')
    }
  }

  function logout() {
    localStorage.removeItem('token')
    localStorage.removeItem('role')
    setToken('')
    setRole('')
    setCalls([])
    setSelected(null)
    setAnalytics(null)
  }

  async function loadCalls(t = token) {
    const next = await fetchCalls(t)
    setCalls(next)
  }

  async function openCall(callId: string) {
    try {
      const data = await fetchCallDetail(token, callId)
      setSelected(data)
      setHighlight([])
      setView('detail')
    } catch {
      setError('Failed to load call')
    }
  }

  async function loadAnalytics() {
    setError('')
    setView('dashboard')
    setAnalyticsLoading(true)
    try {
      setAnalytics(await fetchAnalytics(token))
    } catch {
      setError('Failed to load analytics')
    } finally {
      setAnalyticsLoading(false)
    }
  }

  async function upload(e: FormEvent) {
    e.preventDefault()
    setError('')
    try {
      const payload = JSON.parse(uploadText)
      const result = await uploadCalls(token, payload)
      setUploadText('')
      setUploadNotice(formatUpload(result))
      await loadCalls()
      setView(result.held.length > 0 ? 'review' : 'list')
    } catch (err) {
      setError(
        err instanceof SyntaxError
          ? 'Upload JSON must be a call object or array of calls'
          : err instanceof Error
            ? err.message
            : 'Upload failed',
      )
    }
  }

  useEffect(() => {
    if (!token) return
    loadCalls().catch((err) => setError(String(err)))
  }, [token])

  const evidenceSet = useMemo(() => new Set(highlight), [highlight])
  const dashboardStats = useMemo(() => buildDashboardStats(analytics), [analytics])
  const reviewCalls = useMemo(
    () => calls.filter((call) => call.status === 'human_review' || call.status === 'held'),
    [calls],
  )

  function goTo(next: NavTarget) {
    setSidebarOpen(false)
    setError('')
    if (next === 'dashboard') {
      void loadAnalytics()
      return
    }
    setView(next)
  }

  if (!token) {
    return (
      <LoginPage
        username={username}
        password={password}
        error={error}
        onUsernameChange={setUsername}
        onPasswordChange={setPassword}
        onSubmit={login}
      />
    )
  }

  return (
    <div className={`admin-shell${sidebarOpen ? ' sidebar-open' : ''}`}>
      <Sidebar role={role} active={navActive} onNavigate={goTo} onLogout={logout} />

      {sidebarOpen && (
        <button
          type="button"
          className="sidebar-backdrop"
          aria-label="Close menu"
          onClick={() => setSidebarOpen(false)}
        />
      )}

      <div className="admin-main">
        <Topbar
          title={pageTitle}
          view={view}
          callCount={calls.length}
          showBack={Boolean(selected)}
          onOpenMenu={() => setSidebarOpen(true)}
          onBack={() => goTo('list')}
        />

        <main className="admin-content">
          {error && <p className="error">{error}</p>}

          {view === 'list' && <CallsTable calls={calls} onOpenCall={openCall} />}

          {view === 'upload' && (
            <UploadForm
              uploadText={uploadText}
              notice={uploadNotice}
              onUploadTextChange={setUploadText}
              onSubmit={upload}
            />
          )}

          {view === 'review' && (
            <CallsTable
              calls={reviewCalls}
              onOpenCall={openCall}
              emptyLabel="Review queue is empty."
            />
          )}

          {view === 'dashboard' && (
            <Dashboard
              analytics={analytics}
              loading={analyticsLoading}
              stats={dashboardStats}
              onRefresh={() => void loadAnalytics()}
            />
          )}

          {view === 'detail' && selected && (
            <CallDetailView
              call={selected}
              evidenceSet={evidenceSet}
              onHighlight={setHighlight}
            />
          )}
        </main>
      </div>
    </div>
  )
}

function formatUpload(result: UploadResult) {
  const held = result.held
    .map((item) => `${item.call_id ?? `row ${item.index + 1}`}: ${item.reason}`)
    .join('; ')
  return [
    `Accepted ${result.accepted.length}`,
    `duplicates ${result.duplicates.length}`,
    `held ${result.held.length}`,
    held ? `(${held})` : '',
  ]
    .filter(Boolean)
    .join(', ')
}
