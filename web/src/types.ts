export type Role = 'supervisor' | 'agent'

export type View = 'list' | 'detail' | 'dashboard' | 'upload'

export type NavTarget = 'list' | 'upload' | 'dashboard'

export type ItemResult = {
  verdict: string
  evidence: number[]
  reason: string
}

export type CallSummary = {
  call_id: string
  agent_id: string
  agent_name: string
  started_at: string
  language: string
  status: string
  audit?: Record<string, ItemResult> | null
}

export type CallDetail = CallSummary & {
  transcript: {
    turns: { n: number; speaker: string; text: string }[]
  }
  model?: string
  latency_ms?: number
  cost_usd?: number
}

export type Analytics = {
  by_item: { checklist_item: string; pass_rate: number | null }[]
  by_agent: { agent_id: string; pass_rate: number | null }[]
  by_day: { day: string; pass_rate: number | null }[]
}

export type DashboardStats = {
  overall: number | null
  items: number
  agents: number
  days: number
  byItem: Analytics['by_item']
  byAgent: Analytics['by_agent']
  byDay: Analytics['by_day']
}
