import type { CallSummary } from '../types'

type CallsTableProps = {
  calls: CallSummary[]
  onOpenCall: (callId: string) => void
  emptyLabel?: string
}

export function CallsTable({ calls, onOpenCall, emptyLabel }: CallsTableProps) {
  return (
    <section className="panel content-panel">
      <table className="calls-table">
        <thead>
          <tr>
            <th>Call ID</th>
            <th>Agent</th>
            <th>Started</th>
            <th>Status</th>
            <th className="col-actions">Actions</th>
          </tr>
        </thead>
        <tbody>
          {calls.length === 0 ? (
            <tr className="empty-row">
              <td colSpan={5}>{emptyLabel ?? 'No calls yet. Upload a transcript to get started.'}</td>
            </tr>
          ) : (
            calls.map((c) => (
              <tr key={c.call_id}>
                <td>
                  <code className="mono">{c.call_id}</code>
                </td>
                <td>
                  {c.agent_name}
                  <span className="muted"> ({c.agent_id})</span>
                </td>
                <td>{new Date(c.started_at).toLocaleString()}</td>
                <td>
                  <span className="status-pill">{c.status}</span>
                </td>
                <td className="col-actions">
                  <button
                    type="button"
                    className="btn btn-secondary btn-details"
                    onClick={() => onOpenCall(c.call_id)}
                  >
                    Details
                    <span className="btn-arrow" aria-hidden="true">
                      →
                    </span>
                  </button>
                </td>
              </tr>
            ))
          )}
        </tbody>
      </table>
    </section>
  )
}
