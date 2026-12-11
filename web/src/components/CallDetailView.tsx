import type { CallDetail } from '../types'

type CallDetailViewProps = {
  call: CallDetail
  evidenceSet: Set<number>
  onHighlight: (evidence: number[]) => void
}

export function CallDetailView({ call, evidenceSet, onHighlight }: CallDetailViewProps) {
  return (
    <section className="detail">
      <div className="panel">
        <h2>
          {call.call_id} <span className="muted">{call.status}</span>
        </h2>
        <p>
          {call.agent_name} ({call.agent_id}) · {new Date(call.started_at).toLocaleString()}
        </p>
        {call.call_score != null && (
          <p>Call score: {Math.round(call.call_score * 100)}% of applicable items passed</p>
        )}
        {(call.policy_version || call.prompt_version || call.model) && (
          <p className="muted">
            {[call.policy_version, call.prompt_version, call.model].filter(Boolean).join(' · ')}
          </p>
        )}
        {call.review_reason && <p>Review: {call.review_reason}</p>}
        {call.hold_reason && <p>Held: {call.hold_reason}</p>}
        <div className="verdicts">
          {call.audit &&
            Object.entries(call.audit).map(([key, item]) => (
              <button
                type="button"
                key={key}
                className={`verdict ${item.verdict}`}
                onClick={() => onHighlight(item.evidence || [])}
              >
                <strong>{key}</strong>
                <span>{item.verdict}</span>
                <em>{item.reason}</em>
              </button>
            ))}
        </div>
      </div>
      <div className="panel transcript">
        <h2>Transcript</h2>
        {call.transcript?.turns?.map((turn) => (
          <p key={turn.n} className={evidenceSet.has(turn.n) ? 'turn evidence' : 'turn'}>
            <span className="n">#{turn.n}</span>{' '}
            <span className="speaker">{turn.speaker}</span> {turn.text}
          </p>
        ))}
      </div>
    </section>
  )
}
