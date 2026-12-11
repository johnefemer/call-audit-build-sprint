import type { Analytics, CallDetail, CallSummary, Role } from './types'

export const API_BASE = import.meta.env.VITE_API_BASE_URL || 'http://localhost:8080'

export function authHeaders(token: string) {
  return {
    Authorization: `Bearer ${token}`,
    'Content-Type': 'application/json',
  }
}

export async function loginRequest(username: string, password: string) {
  const res = await fetch(`${API_BASE}/auth/login`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ username, password }),
  })
  if (!res.ok) {
    throw new Error('Login failed')
  }
  return (await res.json()) as { token: string; role: Role }
}

export async function fetchCalls(token: string) {
  const res = await fetch(`${API_BASE}/calls`, { headers: authHeaders(token) })
  if (!res.ok) throw new Error('Failed to load calls')
  const data = await res.json()
  return (data.calls || []) as CallSummary[]
}

export async function fetchCallDetail(token: string, callId: string) {
  const res = await fetch(`${API_BASE}/calls/${callId}`, {
    headers: authHeaders(token),
  })
  if (!res.ok) throw new Error('Failed to load call')
  return (await res.json()) as CallDetail
}

export async function fetchAnalytics(token: string) {
  const res = await fetch(`${API_BASE}/analytics/summary`, {
    headers: authHeaders(token),
  })
  if (!res.ok) throw new Error('Failed to load analytics')
  return (await res.json()) as Analytics
}

export type UploadResult = {
  accepted: string[]
  duplicates: string[]
  held: { index: number; call_id: string | null; reason: string }[]
}

export async function uploadCalls(token: string, payload: unknown) {
  const res = await fetch(`${API_BASE}/calls`, {
    method: 'POST',
    headers: authHeaders(token),
    body: JSON.stringify(payload),
  })
  if (!res.ok) {
    throw new Error(await res.text())
  }
  return (await res.json()) as UploadResult
}
