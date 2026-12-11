import type { Analytics, DashboardStats } from '../types'

export function formatPassRate(rate: number | null | undefined) {
  if (rate == null || Number.isNaN(rate)) return '—'
  return `${(rate * 100).toFixed(0)}%`
}

export function passRateTone(rate: number | null | undefined) {
  if (rate == null || Number.isNaN(rate)) return 'na'
  if (rate >= 0.8) return 'good'
  if (rate >= 0.5) return 'mid'
  return 'low'
}

export function averagePassRate(rows: { pass_rate: number | null }[]) {
  const values = rows
    .map((row) => row.pass_rate)
    .filter((rate): rate is number => rate != null && !Number.isNaN(rate))
  if (values.length === 0) return null
  return values.reduce((sum, rate) => sum + rate, 0) / values.length
}

export function sortByPassRateAsc<T extends { pass_rate: number | null }>(rows: T[]) {
  return [...rows].sort((a, b) => {
    const aRate = a.pass_rate ?? Number.POSITIVE_INFINITY
    const bRate = b.pass_rate ?? Number.POSITIVE_INFINITY
    return aRate - bRate
  })
}

export function buildDashboardStats(analytics: Analytics | null): DashboardStats {
  if (!analytics) {
    return {
      overall: null,
      items: 0,
      agents: 0,
      days: 0,
      callScore: null,
      byItem: [],
      byAgent: [],
      byDay: [],
    }
  }

  return {
    overall: averagePassRate(analytics.by_item),
    items: analytics.by_item.length,
    agents: analytics.by_agent.length,
    days: analytics.by_day.length,
    callScore: analytics.avg_call_score ?? null,
    byItem: sortByPassRateAsc(analytics.by_item),
    byAgent: sortByPassRateAsc(analytics.by_agent),
    byDay: [...analytics.by_day].sort((a, b) => a.day.localeCompare(b.day)),
  }
}
