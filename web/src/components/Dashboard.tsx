import type { Analytics, DashboardStats } from '../types'
import { formatPassRate, passRateTone } from '../utils/analytics'
import { PassRateBar } from './PassRateBar'

type DashboardProps = {
  analytics: Analytics | null
  loading: boolean
  stats: DashboardStats
  onRefresh: () => void
}

export function Dashboard({ analytics, loading, stats, onRefresh }: DashboardProps) {
  return (
    <section className="dashboard">
      <div className="dashboard-head">
        <div>
          <p className="lede">
            Pass rate by checklist item, agent, and business day (Asia/Dhaka). Call score is the
            share of applicable items that passed.
          </p>
        </div>
        <button
          type="button"
          className="btn btn-secondary"
          onClick={onRefresh}
          disabled={loading}
        >
          {loading ? 'Refreshing…' : 'Refresh'}
        </button>
      </div>

      {loading && !analytics ? (
        <div className="panel dashboard-empty">Loading analytics…</div>
      ) : !analytics ? (
        <div className="panel dashboard-empty">No analytics available yet.</div>
      ) : (
        <>
          <div className="kpi-row">
            <div className="kpi">
              <span className="kpi-label">Overall pass rate</span>
              <strong className={`kpi-value ${passRateTone(stats.overall)}`}>
                {formatPassRate(stats.overall)}
              </strong>
              <span className="kpi-meta">Across checklist items</span>
            </div>
            <div className="kpi">
              <span className="kpi-label">Checklist items</span>
              <strong className="kpi-value">{stats.items}</strong>
              <span className="kpi-meta">Tracked in audits</span>
            </div>
            <div className="kpi">
              <span className="kpi-label">Agents</span>
              <strong className="kpi-value">{stats.agents}</strong>
              <span className="kpi-meta">With scored calls</span>
            </div>
            <div className="kpi">
              <span className="kpi-label">Call score</span>
              <strong className={`kpi-value ${passRateTone(stats.callScore)}`}>
                {formatPassRate(stats.callScore)}
              </strong>
              <span className="kpi-meta">Applicable items passed</span>
            </div>
            <div className="kpi">
              <span className="kpi-label">Days</span>
              <strong className="kpi-value">{stats.days}</strong>
              <span className="kpi-meta">With audit volume</span>
            </div>
          </div>

          <div className="dashboard-grid">
            <div className="panel admin-panel">
              <div className="admin-panel-head">
                <h3>By checklist item</h3>
                <span className="muted">Worst first</span>
              </div>
              {stats.byItem.length === 0 ? (
                <p className="dashboard-empty">No item data</p>
              ) : (
                <table className="admin-table">
                  <thead>
                    <tr>
                      <th>Item</th>
                      <th>Pass rate</th>
                    </tr>
                  </thead>
                  <tbody>
                    {stats.byItem.map((row) => (
                      <tr key={row.checklist_item}>
                        <td>{row.checklist_item}</td>
                        <td>
                          <PassRateBar rate={row.pass_rate} />
                        </td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              )}
            </div>

            <div className="panel admin-panel">
              <div className="admin-panel-head">
                <h3>By agent</h3>
                <span className="muted">Worst first</span>
              </div>
              {stats.byAgent.length === 0 ? (
                <p className="dashboard-empty">No agent data</p>
              ) : (
                <table className="admin-table">
                  <thead>
                    <tr>
                      <th>Agent</th>
                      <th>Pass rate</th>
                    </tr>
                  </thead>
                  <tbody>
                    {stats.byAgent.map((row) => (
                      <tr key={row.agent_id}>
                        <td>
                          <code className="mono">{row.agent_id}</code>
                        </td>
                        <td>
                          <PassRateBar rate={row.pass_rate} />
                        </td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              )}
            </div>

            <div className="panel admin-panel">
              <div className="admin-panel-head">
                <h3>By day</h3>
                <span className="muted">Chronological</span>
              </div>
              {stats.byDay.length === 0 ? (
                <p className="dashboard-empty">No daily data</p>
              ) : (
                <table className="admin-table">
                  <thead>
                    <tr>
                      <th>Day</th>
                      <th>Pass rate</th>
                    </tr>
                  </thead>
                  <tbody>
                    {stats.byDay.map((row) => (
                      <tr key={row.day}>
                        <td>{row.day}</td>
                        <td>
                          <PassRateBar rate={row.pass_rate} />
                        </td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              )}
            </div>
          </div>
        </>
      )}
    </section>
  )
}
