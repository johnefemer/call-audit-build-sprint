export type Role = 'supervisor' | 'agent'

export type View = 'list' | 'detail' | 'dashboard' | 'upload' | 'review'

export type NavTarget = 'list' | 'upload' | 'review' | 'dashboard'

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
  hold_reason?: string | null
  review_reason?: string | null
  audit?: Record<string, ItemResult> | null
}

export type CallDetail = CallSummary & {
  transcript: {
    turns: { n: number; speaker: string; text: string }[]
  }
  model?: string
  policy_version?: string | null
  prompt_version?: string | null
  call_score?: number | null
  latency_ms?: number
  cost_usd?: number
}

export type Analytics = {
  by_item: { checklist_item: string; pass_rate: number | null }[]
  by_agent: { agent_id: string; pass_rate: number | null }[]
  by_day: { day: string; pass_rate: number | null }[]
  avg_call_score?: number | null
  timezone?: string
}

export type DashboardStats = {
  overall: number | null
  items: number
  agents: number
  days: number
  callScore: number | null
  byItem: Analytics['by_item']
  byAgent: Analytics['by_agent']
  byDay: Analytics['by_day']
}
