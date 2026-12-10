import { formatPassRate, passRateTone } from '../utils/analytics'

export function PassRateBar({ rate }: { rate: number | null }) {
  const tone = passRateTone(rate)
  const width = rate == null ? 0 : Math.max(0, Math.min(100, rate * 100))
  return (
    <div className="rate-cell">
      <div className="rate-track" aria-hidden="true">
        <div className={`rate-fill ${tone}`} style={{ width: `${width}%` }} />
      </div>
      <span className={`rate-value ${tone}`}>{formatPassRate(rate)}</span>
    </div>
  )
}
