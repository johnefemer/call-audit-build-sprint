import { useEffect, useMemo, useState } from "react";
import type { FormEvent, ReactNode } from "react";
import {
  ArrowLeft,
  CheckCircle2,
  ChevronLeft,
  ChevronRight,
  ClipboardCheck,
  Clock3,
  Eye,
  EyeOff,
  FileJson,
  KeyRound,
  Languages,
  LayoutDashboard,
  List,
  LogIn,
  LogOut,
  Phone,
  RefreshCw,
  Search,
  ShieldAlert,
  Upload,
  UserRound,
} from "lucide-react";

const API = import.meta.env.VITE_API_BASE_URL ?? "http://127.0.0.1:8080";

type Role = "supervisor" | "agent";
type View = "overview" | "list" | "upload" | "dashboard";

type CallListItem = {
  call_id: string;
  agent_id: string;
  language: string;
  status: string | null;
  started_at?: string;
};

type Turn = { n: number; speaker: string; text: string };

type Item = {
  item: string;
  verdict: string;
  evidence: number[];
  reason: string;
};

type Detail = {
  call_id: string;
  agent_id: string;
  started_at?: string;
  language?: string;
  transcript: { turns: Turn[]; agent_name: string };
  audit: { status: string; items: Item[]; model?: string | null } | null;
};

type Rate = { key: string; pass_rate: number | null; counted: number };

type Metrics = {
  done: number;
  needs_review: number;
  failed: number;
  held: number;
  avg_latency_ms: number | null;
  avg_cost_usd: number | null;
};

type Stats = { items: Rate[]; agents: Rate[]; days: Rate[] };

async function api(path: string, token: string, init?: RequestInit) {
  const response = await fetch(`${API}${path}`, {
    ...init,
    headers: {
      authorization: `Bearer ${token}`,
      ...(init?.body ? { "content-type": "application/json" } : {}),
      ...(init?.headers ?? {}),
    },
  });
  const body = await response.json().catch(() => ({}));
  return { status: response.status, body };
}

function statusTone(status: string | null) {
  switch (status) {
    case "done":
      return "bg-emerald-50 text-emerald-800 ring-emerald-200";
    case "queued":
      return "bg-amber-50 text-amber-800 ring-amber-200";
    case "held":
      return "bg-rose-50 text-rose-800 ring-rose-200";
    case "needs_review":
      return "bg-orange-50 text-orange-800 ring-orange-200";
    case "failed":
      return "bg-red-50 text-red-800 ring-red-200";
    default:
      return "bg-slate-100 text-slate-600 ring-slate-200";
  }
}

function StatusBadge({ status }: { status: string | null }) {
  const label = status ?? "none";
  return (
    <span className={`inline-flex items-center gap-1 rounded-full px-2.5 py-0.5 text-xs font-medium ring-1 ring-inset ${statusTone(status)}`}>
      {status === "done" ? <CheckCircle2 className="size-3.5" aria-hidden /> : null}
      {status === "queued" ? <Clock3 className="size-3.5" aria-hidden /> : null}
      {status === "held" || status === "needs_review" || status === "failed" ? <ShieldAlert className="size-3.5" aria-hidden /> : null}
      {label.replaceAll("_", " ")}
    </span>
  );
}

function verdictTone(verdict: string) {
  if (verdict === "pass") return "bg-emerald-50 text-emerald-800";
  if (verdict === "fail") return "bg-rose-50 text-rose-800";
  return "bg-slate-100 text-slate-600";
}

function formatWhen(value?: string) {
  if (!value) return "—";
  const date = new Date(value);
  if (Number.isNaN(date.getTime())) return value;
  return date.toLocaleString();
}

function NavButton({
  active,
  onClick,
  icon,
  children,
}: {
  active?: boolean;
  onClick: () => void;
  icon: ReactNode;
  children: ReactNode;
}) {
  return (
    <button
      type="button"
      onClick={onClick}
      className={`inline-flex w-full shrink-0 items-center gap-2 whitespace-nowrap rounded-lg px-3 py-2 text-left text-sm font-medium transition lg:w-full ${
        active ? "bg-teal-700 text-white" : "text-slate-600 hover:bg-slate-100"
      }`}
    >
      {icon}
      {children}
    </button>
  );
}

export function App() {
  const [token, setToken] = useState("");
  const [username, setUsername] = useState("");
  const [password, setPassword] = useState("");
  const [showPassword, setShowPassword] = useState(false);
  const [signedInAs, setSignedInAs] = useState("");
  const [role, setRole] = useState<Role | null>(null);
  const [agentId, setAgentId] = useState<string | null>(null);
  const [permissions, setPermissions] = useState<string[]>([]);
  const [view, setView] = useState<View>("overview");
  const [calls, setCalls] = useState<CallListItem[]>([]);
  const [page, setPage] = useState(1);
  const [detail, setDetail] = useState<Detail | null>(null);
  const [uploadText, setUploadText] = useState("");
  const [uploadResult, setUploadResult] = useState("");
  const [stats, setStats] = useState<Stats | null>(null);
  const [metrics, setMetrics] = useState<Metrics | null>(null);
  const [error, setError] = useState("");
  const [loading, setLoading] = useState(false);
  const [query, setQuery] = useState("");
  const [statusFilter, setStatusFilter] = useState("all");

  const can = (permission: string) => permissions.includes(permission);

  function clearSession() {
    setToken("");
    setRole(null);
    setSignedInAs("");
    setAgentId(null);
    setPermissions([]);
    setDetail(null);
    setCalls([]);
    setStats(null);
    setMetrics(null);
    setQuery("");
    setStatusFilter("all");
    setPage(1);
    setView("overview");
    setUploadText("");
    setUploadResult("");
  }

  async function login(event: FormEvent) {
    event.preventDefault();
    setLoading(true);
    try {
      const response = await fetch(`${API}/login`, {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({ username, password }),
      });
      const body = await response.json().catch(() => ({}));
      if (response.status === 401) {
        setError("Username or password is wrong.");
        return;
      }
      if (response.status !== 200) {
        setError("Login failed. Try again.");
        return;
      }
      setToken(body.token);
      setRole(body.role);
      setSignedInAs(body.username ?? username);
      setAgentId(body.agent_id ?? null);
      setPermissions(Array.isArray(body.permissions) ? body.permissions : []);
      setPassword("");
      setError("");
      setView("overview");
      setPage(1);
    } catch {
      setError("The API is not reachable.");
    } finally {
      setLoading(false);
    }
  }

  async function logout() {
    if (token) {
      await api("/logout", token, { method: "POST" }).catch(() => undefined);
    }
    clearSession();
  }

  async function loadCalls(nextPage = page) {
    const result = await api(`/calls?page=${nextPage}&page_size=20`, token);
    if (result.status === 401) {
      clearSession();
      setError("Session ended. Sign in again.");
      return;
    }
    if (result.status === 403) {
      setError("You do not have permission to read calls.");
      setCalls([]);
      return;
    }
    if (result.status === 200) setCalls(result.body.calls ?? []);
  }

  async function loadOverview() {
    setLoading(true);
    try {
      const requests: Promise<void>[] = [loadCalls(page)];
      if (can("metrics.read")) {
        requests.push(
          api("/metrics", token).then((result) => {
            if (result.status === 200) setMetrics(result.body);
          }),
        );
      }
      if (can("stats.read")) {
        requests.push(
          Promise.all([
            api("/stats/items", token),
            api("/stats/agents", token),
            api("/stats/days", token),
          ]).then(([items, agents, days]) => {
            setStats({
              items: items.body.items ?? [],
              agents: agents.body.agents ?? [],
              days: days.body.days ?? [],
            });
          }),
        );
      }
      await Promise.all(requests);
    } finally {
      setLoading(false);
    }
  }

  useEffect(() => {
    if (!token) return;
    void loadOverview();
    const callId = new URLSearchParams(window.location.search).get("call");
    if (callId) void openCall(callId);
  }, [token, page]);

  async function openCall(callId: string) {
    const result = await api(`/calls/${callId}`, token);
    if (result.status === 401) {
      clearSession();
      setError("Session ended. Sign in again.");
      return;
    }
    if (result.status === 200) {
      setDetail(result.body);
      setError("");
    } else setError("Call not found");
  }

  function describeUpload(status: number, body: Record<string, unknown>) {
    if (status === 403) return "This upload is not allowed for your account.";
    const rows = Array.isArray(body.results) ? body.results as Record<string, unknown>[] : [body];
    return rows.map((row) => {
      const callId = String(row.call_id ?? "");
      if (row.status === "forbidden" || status === 403) return `${callId}: not allowed for this account.`;
      if (row.status === "held") return `${callId}: held. ${String(row.reason ?? "")}`;
      if (row.status === "duplicate") return `${callId}: duplicate. The earlier audit is unchanged.`;
      if (row.status === "conflict" || status === 409) return `${callId}: conflict. This call id already has different content.`;
      if (status === 422) return "The body is not a call or an array of calls.";
      if (row.status === "queued") return `${callId}: accepted.`;
      return `${callId}: ${String(row.status ?? status)}`;
    }).join("\n");
  }

  async function upload(event: FormEvent) {
    event.preventDefault();
    setLoading(true);
    try {
      const result = await api("/calls", token, { method: "POST", body: uploadText });
      if (result.status === 401) {
        clearSession();
        setError("Session ended. Sign in again.");
        return;
      }
      setUploadResult(describeUpload(result.status, result.body));
      await loadCalls(page);
    } finally {
      setLoading(false);
    }
  }

  const visibleCalls = useMemo(() => {
    const needle = query.trim().toLowerCase();
    return calls.filter((call) => {
      const status = call.status ?? "none";
      if (statusFilter !== "all" && status !== statusFilter) return false;
      if (!needle) return true;
      return [call.call_id, call.agent_id, call.language, status].some((value) =>
        value.toLowerCase().includes(needle),
      );
    });
  }, [calls, query, statusFilter]);

  if (!token || !role) {
    return (
      <main className="flex min-h-screen items-center justify-center bg-[radial-gradient(circle_at_top,_#e6f4f1,_#f4f6f8_45%)] px-4 py-10">
        <form className="w-full max-w-md rounded-2xl bg-white p-8 shadow-sm ring-1 ring-slate-200" onSubmit={login}>
          <div className="mb-6 flex items-center gap-3">
            <span className="flex size-11 items-center justify-center rounded-xl bg-teal-700 text-white">
              <ClipboardCheck className="size-6" aria-hidden />
            </span>
            <div>
              <h1 className="text-xl font-semibold tracking-tight">Call Audit</h1>
              <p className="text-sm text-slate-500">Sign in to review calls for your role.</p>
            </div>
          </div>
          <label className="mb-2 block text-sm font-medium text-slate-700" htmlFor="username">
            Username
          </label>
          <div className="mb-4 flex items-center gap-2 rounded-lg bg-slate-50 px-3 ring-1 ring-slate-200 focus-within:ring-2 focus-within:ring-teal-600">
            <UserRound className="size-4 shrink-0 text-slate-400" aria-hidden />
            <input
              id="username"
              className="w-full bg-transparent py-2.5 text-sm outline-none"
              autoComplete="username"
              value={username}
              onChange={(event) => setUsername(event.target.value)}
            />
          </div>
          <label className="mb-2 block text-sm font-medium text-slate-700" htmlFor="password">
            Password
          </label>
          <div className="mb-4 flex items-center gap-2 rounded-lg bg-slate-50 px-3 ring-1 ring-slate-200 focus-within:ring-2 focus-within:ring-teal-600">
            <KeyRound className="size-4 shrink-0 text-slate-400" aria-hidden />
            <input
              id="password"
              className="w-full bg-transparent py-2.5 text-sm outline-none"
              type={showPassword ? "text" : "password"}
              autoComplete="current-password"
              value={password}
              onChange={(event) => setPassword(event.target.value)}
            />
            <button
              type="button"
              className="text-slate-500 hover:text-slate-800"
              onClick={() => setShowPassword((value) => !value)}
              aria-label={showPassword ? "Hide password" : "Show password"}
            >
              {showPassword ? <EyeOff className="size-4" aria-hidden /> : <Eye className="size-4" aria-hidden />}
            </button>
          </div>
          <button
            type="submit"
            disabled={loading}
            className="inline-flex w-full items-center justify-center gap-2 rounded-lg bg-teal-700 px-4 py-2.5 text-sm font-medium text-white hover:bg-teal-800 disabled:opacity-60"
          >
            <LogIn className="size-4" aria-hidden />
            {loading ? "Signing in..." : "Login"}
          </button>
          {error && (
            <p className="mt-4 flex items-center gap-2 rounded-lg bg-rose-50 px-3 py-2 text-sm text-rose-800">
              <ShieldAlert className="size-4" aria-hidden />
              {error}
            </p>
          )}
        </form>
      </main>
    );
  }

  const evidence = new Set(detail?.audit?.items.flatMap((item) => item.evidence) ?? []);
  const title = detail
    ? detail.call_id
    : view === "overview"
      ? "Overview"
      : view === "list"
        ? "Calls"
        : view === "upload"
          ? "Upload"
          : "Dashboard";

  return (
    <div className="min-h-screen lg:grid lg:grid-cols-[240px_1fr]">
      <aside className="border-b border-slate-200 bg-white lg:min-h-screen lg:border-b-0 lg:border-r">
        <div className="flex items-center gap-3 px-4 py-4">
          <span className="flex size-10 items-center justify-center rounded-xl bg-teal-700 text-white">
            <ClipboardCheck className="size-5" aria-hidden />
          </span>
          <div>
            <p className="text-sm font-semibold tracking-tight">Call Audit</p>
            <p className="text-xs text-slate-500">QA workspace</p>
          </div>
        </div>
        <nav className="flex gap-1 overflow-x-auto px-3 pb-3 lg:flex-col lg:overflow-visible">
          <NavButton active={view === "overview" && !detail} onClick={() => { setView("overview"); setDetail(null); }} icon={<LayoutDashboard className="size-4" aria-hidden />}>
            Overview
          </NavButton>
          <NavButton active={view === "list" && !detail} onClick={() => { setView("list"); setDetail(null); }} icon={<List className="size-4" aria-hidden />}>
            Calls
          </NavButton>
          {can("calls.upload") && (
            <NavButton active={view === "upload" && !detail} onClick={() => { setView("upload"); setDetail(null); }} icon={<Upload className="size-4" aria-hidden />}>
              Upload
            </NavButton>
          )}
          {can("stats.read") && (
            <NavButton active={view === "dashboard" && !detail} onClick={() => { setView("dashboard"); setDetail(null); void loadOverview(); }} icon={<Phone className="size-4" aria-hidden />}>
              Pass rates
            </NavButton>
          )}
        </nav>
        <div className="hidden border-t border-slate-100 px-4 py-4 lg:block">
          <p className="text-sm font-medium text-slate-800">{signedInAs}</p>
          <p className="mt-1 text-xs capitalize text-slate-500">{role}{agentId ? ` · ${agentId}` : ""}</p>
          <button
            type="button"
            onClick={() => { void logout(); }}
            className="mt-3 inline-flex items-center gap-2 rounded-lg px-3 py-2 text-sm font-medium text-slate-600 ring-1 ring-slate-200 hover:bg-slate-50"
          >
            <LogOut className="size-4" aria-hidden />
            Logout
          </button>
        </div>
      </aside>

      <div className="min-w-0">
        <header className="border-b border-slate-200 bg-white">
          <div className="flex flex-col gap-3 px-4 py-4 sm:flex-row sm:items-center sm:justify-between">
            <div>
              <h1 className="text-lg font-semibold tracking-tight">{title}</h1>
              <p className="text-sm text-slate-500">
                {role === "supervisor" ? "All agents" : `Own calls${agentId ? ` for ${agentId}` : ""}`}
              </p>
            </div>
            <div className="flex items-center gap-2">
              <button
                type="button"
                onClick={() => { void loadOverview(); }}
                className="inline-flex items-center gap-2 rounded-lg px-3 py-2 text-sm font-medium text-slate-600 ring-1 ring-slate-200 hover:bg-slate-50"
              >
                <RefreshCw className={`size-4 ${loading ? "animate-spin" : ""}`} aria-hidden />
                Refresh
              </button>
              <button
                type="button"
                onClick={() => { void logout(); }}
                className="inline-flex items-center gap-2 rounded-lg px-3 py-2 text-sm font-medium text-slate-600 ring-1 ring-slate-200 hover:bg-slate-50 lg:hidden"
              >
                <LogOut className="size-4" aria-hidden />
                Logout
              </button>
            </div>
          </div>
        </header>

        <main className="px-4 py-6">
          {view === "overview" && !detail && (
            <section className="space-y-5">
              <div className="grid gap-3 sm:grid-cols-2 lg:grid-cols-4">
                <MetricCard label="Done" value={metrics?.done} tone="text-emerald-700" />
                <MetricCard label="Needs review" value={metrics?.needs_review} tone="text-orange-700" />
                <MetricCard label="Failed" value={metrics?.failed} tone="text-rose-700" />
                <MetricCard label="Held" value={role === "supervisor" ? metrics?.held : undefined} fallback={role === "agent" ? "Supervisor only" : "—"} tone="text-slate-700" />
              </div>
              <div className="grid gap-3 sm:grid-cols-2">
                <MetricCard label="Average latency" value={metrics?.avg_latency_ms == null ? undefined : Math.round(metrics.avg_latency_ms)} suffix=" ms" tone="text-slate-800" />
                <MetricCard label="Average cost" value={metrics?.avg_cost_usd == null ? undefined : metrics.avg_cost_usd} digits={4} tone="text-slate-800" />
              </div>
              <CallTable
                calls={calls.slice(0, 8)}
                onOpen={openCall}
                empty="No calls yet."
                heading="Recent calls"
              />
              <RateTable title="Pass rate by item" rows={stats?.items ?? []} />
            </section>
          )}

          {view === "list" && !detail && (
            <section className="space-y-3">
              <div className="flex flex-col gap-3 rounded-2xl bg-white p-4 shadow-sm ring-1 ring-slate-200 sm:flex-row sm:items-center">
                <label className="flex flex-1 items-center gap-2 rounded-lg bg-slate-50 px-3 ring-1 ring-slate-200">
                  <Search className="size-4 text-slate-400" aria-hidden />
                  <input
                    className="w-full bg-transparent py-2 text-sm outline-none"
                    placeholder="Filter this page by call, agent, or language"
                    value={query}
                    onChange={(event) => setQuery(event.target.value)}
                  />
                </label>
                <select
                  className="rounded-lg bg-slate-50 px-3 py-2 text-sm ring-1 ring-slate-200"
                  value={statusFilter}
                  onChange={(event) => setStatusFilter(event.target.value)}
                >
                  <option value="all">All statuses</option>
                  <option value="done">Done</option>
                  <option value="queued">Queued</option>
                  <option value="needs_review">Needs review</option>
                  <option value="held">Held</option>
                  <option value="failed">Failed</option>
                </select>
              </div>
              <CallTable calls={visibleCalls} onOpen={openCall} empty="No calls match this page." heading={`${visibleCalls.length} shown`} />
              <div className="flex items-center justify-between rounded-2xl bg-white px-4 py-3 shadow-sm ring-1 ring-slate-200">
                <button
                  type="button"
                  disabled={page <= 1}
                  onClick={() => setPage(page - 1)}
                  className="inline-flex items-center gap-1 rounded-lg px-3 py-1.5 text-sm font-medium text-slate-700 ring-1 ring-slate-200 hover:bg-slate-50 disabled:cursor-not-allowed disabled:opacity-40"
                >
                  <ChevronLeft className="size-4" aria-hidden />
                  Previous
                </button>
                <span className="text-sm text-slate-500">Page {page}</span>
                <button
                  type="button"
                  disabled={calls.length < 20}
                  onClick={() => setPage(page + 1)}
                  className="inline-flex items-center gap-1 rounded-lg px-3 py-1.5 text-sm font-medium text-slate-700 ring-1 ring-slate-200 hover:bg-slate-50 disabled:cursor-not-allowed disabled:opacity-40"
                >
                  Next
                  <ChevronRight className="size-4" aria-hidden />
                </button>
              </div>
            </section>
          )}

          {detail && (
            <section className="rounded-2xl bg-white p-5 shadow-sm ring-1 ring-slate-200 sm:p-6">
              <button
                type="button"
                onClick={() => setDetail(null)}
                className="mb-4 inline-flex items-center gap-1.5 text-sm font-medium text-slate-600 hover:text-slate-900"
              >
                <ArrowLeft className="size-4" aria-hidden />
                Back
              </button>
              <div className="mb-5 flex flex-wrap items-start justify-between gap-3">
                <div>
                  <h2 className="text-xl font-semibold tracking-tight">{detail.call_id}</h2>
                  <p className="mt-1 flex flex-wrap items-center gap-3 text-sm text-slate-500">
                    <span className="inline-flex items-center gap-1.5">
                      <UserRound className="size-3.5" aria-hidden />
                      {detail.transcript.agent_name} · {detail.agent_id}
                    </span>
                    {detail.language ? (
                      <span className="inline-flex items-center gap-1.5">
                        <Languages className="size-3.5" aria-hidden />
                        {detail.language}
                      </span>
                    ) : null}
                    <span>{formatWhen(detail.started_at)}</span>
                  </p>
                </div>
                <StatusBadge status={detail.audit?.status ?? null} />
              </div>
              <div className="grid gap-5 lg:grid-cols-[1.2fr_0.8fr]">
                <div>
                  <h3 className="mb-3 text-sm font-semibold text-slate-700">Transcript</h3>
                  <div className="space-y-2">
                    {detail.transcript.turns.map((turn) => {
                      const marked = evidence.has(turn.n);
                      const agentTurn = turn.speaker === "agent";
                      return (
                        <div
                          key={turn.n}
                          id={`turn-${turn.n}`}
                          className={`rounded-xl px-3 py-2 text-sm leading-6 ${
                            marked ? "bg-amber-50 ring-1 ring-amber-200" : agentTurn ? "bg-teal-50" : "bg-slate-50"
                          }`}
                        >
                          <p className="mb-1 text-xs font-semibold uppercase tracking-wide text-slate-500">
                            {turn.n}. {turn.speaker}
                            {marked ? <span className="ml-2 normal-case text-amber-800">evidence</span> : null}
                          </p>
                          <p>{turn.text}</p>
                        </div>
                      );
                    })}
                  </div>
                </div>
                <div>
                  <h3 className="mb-3 flex items-center gap-2 text-sm font-semibold text-slate-700">
                    <ClipboardCheck className="size-4 text-teal-700" aria-hidden />
                    Audit {detail.audit?.status ? detail.audit.status.replaceAll("_", " ") : "none"}
                  </h3>
                  <ul className="space-y-2">
                    {(detail.audit?.items ?? []).map((item) => (
                      <li key={item.item} className="rounded-xl bg-slate-50 px-3 py-3">
                        <div className="mb-1 flex items-center justify-between gap-2">
                          <span className="text-sm font-medium">{item.item.replaceAll("_", " ")}</span>
                          <span className={`rounded-full px-2 py-0.5 text-xs font-medium ${verdictTone(item.verdict)}`}>
                            {item.verdict.replaceAll("_", " ")}
                          </span>
                        </div>
                        <p className="text-sm text-slate-600">{item.reason}</p>
                        <p className="mt-1 text-xs text-slate-500">
                          Evidence{" "}
                          {item.evidence.length === 0
                            ? "none"
                            : item.evidence.map((turn) => (
                                <a key={turn} className="mr-1 text-teal-800 hover:underline" href={`#turn-${turn}`}>
                                  {turn}
                                </a>
                              ))}
                        </p>
                      </li>
                    ))}
                  </ul>
                  {(detail.audit?.items ?? []).length === 0 && (
                    <p className="text-sm text-slate-500">No audit items yet.</p>
                  )}
                </div>
              </div>
            </section>
          )}

          {view === "upload" && !detail && can("calls.upload") && (
            <form className="rounded-2xl bg-white p-5 shadow-sm ring-1 ring-slate-200 sm:p-6" onSubmit={upload}>
              <h2 className="mb-1 flex items-center gap-2 text-base font-semibold">
                <Upload className="size-4 text-teal-700" aria-hidden />
                Upload calls
              </h2>
              <p className="mb-4 text-sm text-slate-500">
                {role === "agent"
                  ? `Paste one call, or an array of calls, for ${agentId ?? "your agent id"}.`
                  : "Paste one call, or an array of calls. A JSON file fills the same box."}
              </p>
              <label className="mb-4 flex cursor-pointer items-center gap-3 rounded-xl border border-dashed border-slate-300 bg-slate-50 px-4 py-4 text-sm text-slate-600 hover:bg-slate-100">
                <FileJson className="size-5 text-teal-700" aria-hidden />
                <span>Choose a JSON file</span>
                <input
                  className="sr-only"
                  type="file"
                  accept="application/json,.json"
                  onChange={(event) => {
                    const file = event.target.files?.[0];
                    if (!file) return;
                    file.text().then(setUploadText);
                  }}
                />
              </label>
              <textarea
                className="mb-4 min-h-64 w-full rounded-xl bg-slate-50 px-3 py-3 font-mono text-sm ring-1 ring-slate-200 outline-none focus:ring-2 focus:ring-teal-600"
                rows={12}
                value={uploadText}
                onChange={(event) => setUploadText(event.target.value)}
                placeholder='{"call_id":"..."}'
              />
              <button
                type="submit"
                disabled={loading || !uploadText.trim()}
                className="inline-flex items-center gap-2 rounded-lg bg-teal-700 px-4 py-2.5 text-sm font-medium text-white hover:bg-teal-800 disabled:opacity-60"
              >
                <Upload className="size-4" aria-hidden />
                {loading ? "Uploading..." : "Upload"}
              </button>
              {uploadResult && (
                <ul className="mt-4 space-y-2">
                  {uploadResult.split("\n").map((line, index) => (
                    <li key={`${index}-${line}`} className="rounded-lg bg-slate-50 px-3 py-2 text-sm text-slate-700 ring-1 ring-slate-200">
                      {line}
                    </li>
                  ))}
                </ul>
              )}
            </form>
          )}

          {view === "dashboard" && !detail && (
            <section className="grid gap-4 xl:grid-cols-2">
              <RateTable title="By item" rows={stats?.items ?? []} />
              <RateTable title="By agent" rows={stats?.agents ?? []} />
              <div className="xl:col-span-2">
                <RateTable title="By day" rows={stats?.days ?? []} />
              </div>
            </section>
          )}

          {error && (
            <p className="mt-4 flex items-center gap-2 rounded-lg bg-rose-50 px-3 py-2 text-sm text-rose-800">
              <ShieldAlert className="size-4" aria-hidden />
              {error}
            </p>
          )}
        </main>
      </div>
    </div>
  );
}

function MetricCard({
  label,
  value,
  tone,
  suffix = "",
  digits,
  fallback = "—",
}: {
  label: string;
  value?: number;
  tone: string;
  suffix?: string;
  digits?: number;
  fallback?: string;
}) {
  const shown = value == null ? fallback : `${digits == null ? value : value.toFixed(digits)}${suffix}`;
  return (
    <div className="rounded-2xl bg-white px-4 py-4 shadow-sm ring-1 ring-slate-200">
      <p className="text-xs font-medium uppercase tracking-wide text-slate-500">{label}</p>
      <p className={`mt-2 text-2xl font-semibold ${tone}`}>{shown}</p>
    </div>
  );
}

function CallTable({
  calls,
  onOpen,
  empty,
  heading,
}: {
  calls: CallListItem[];
  onOpen: (callId: string) => void;
  empty: string;
  heading: string;
}) {
  return (
    <section className="overflow-hidden rounded-2xl bg-white shadow-sm ring-1 ring-slate-200">
      <div className="flex items-center justify-between border-b border-slate-100 px-5 py-4">
        <h2 className="flex items-center gap-2 text-base font-semibold">
          <Phone className="size-4 text-teal-700" aria-hidden />
          {heading}
        </h2>
      </div>
      {calls.length === 0 ? (
        <p className="px-5 py-10 text-center text-sm text-slate-500">{empty}</p>
      ) : (
        <>
          <div className="divide-y divide-slate-100 md:hidden">
            {calls.map((call) => (
              <button
                key={call.call_id}
                type="button"
                onClick={() => onOpen(call.call_id)}
                className="flex w-full items-start justify-between gap-3 px-5 py-3 text-left hover:bg-slate-50"
              >
                <span>
                  <span className="block font-medium text-teal-800">{call.call_id}</span>
                  <span className="mt-1 flex flex-wrap gap-3 text-xs text-slate-500">
                    <span className="inline-flex items-center gap-1">
                      <UserRound className="size-3.5" aria-hidden />
                      {call.agent_id}
                    </span>
                    <span>{formatWhen(call.started_at)}</span>
                  </span>
                </span>
                <StatusBadge status={call.status} />
              </button>
            ))}
          </div>
          <div className="hidden overflow-x-auto md:block">
            <table className="w-full min-w-[40rem] text-left text-sm">
              <thead className="bg-slate-50 text-xs uppercase tracking-wide text-slate-500">
                <tr>
                  <th className="px-5 py-3 font-medium">Call</th>
                  <th className="px-5 py-3 font-medium">Agent</th>
                  <th className="px-5 py-3 font-medium">Language</th>
                  <th className="px-5 py-3 font-medium">Started</th>
                  <th className="px-5 py-3 font-medium">Status</th>
                </tr>
              </thead>
              <tbody>
                {calls.map((call) => (
                  <tr key={call.call_id} className="border-t border-slate-100 hover:bg-slate-50">
                    <td className="px-5 py-3">
                      <button type="button" className="whitespace-nowrap font-medium text-teal-800 hover:underline" onClick={() => onOpen(call.call_id)}>
                        {call.call_id}
                      </button>
                    </td>
                    <td className="whitespace-nowrap px-5 py-3 text-slate-700">
                      <span className="inline-flex items-center gap-1.5">
                        <UserRound className="size-3.5 text-slate-400" aria-hidden />
                        {call.agent_id}
                      </span>
                    </td>
                    <td className="whitespace-nowrap px-5 py-3 text-slate-700">{call.language}</td>
                    <td className="whitespace-nowrap px-5 py-3 text-slate-600">{formatWhen(call.started_at)}</td>
                    <td className="whitespace-nowrap px-5 py-3"><StatusBadge status={call.status} /></td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </>
      )}
    </section>
  );
}

function RateTable({ title, rows }: { title: string; rows: Rate[] }) {
  return (
    <div className="overflow-hidden rounded-2xl bg-white shadow-sm ring-1 ring-slate-200">
      <h3 className="border-b border-slate-100 px-5 py-3 text-sm font-semibold">{title}</h3>
      {rows.length === 0 ? (
        <p className="px-5 py-6 text-sm text-slate-500">No rows yet.</p>
      ) : (
        <div className="overflow-x-auto">
          <table className="w-full text-left text-sm">
            <thead className="bg-slate-50 text-xs uppercase tracking-wide text-slate-500">
              <tr>
                <th className="px-5 py-3 font-medium">Name</th>
                <th className="px-5 py-3 font-medium">Pass rate</th>
                <th className="px-5 py-3 font-medium">Counted</th>
              </tr>
            </thead>
            <tbody>
              {rows.map((row) => {
                const percent = row.pass_rate == null ? null : Math.round(row.pass_rate * 100);
                return (
                  <tr key={row.key} className="border-t border-slate-100">
                    <td className="px-5 py-3 font-medium text-slate-800">{row.key.replaceAll("_", " ")}</td>
                    <td className="px-5 py-3">
                      <div className="flex items-center gap-3">
                        <div className="h-2 w-28 overflow-hidden rounded-full bg-slate-100">
                          <div className="h-full rounded-full bg-teal-600" style={{ width: `${percent ?? 0}%` }} />
                        </div>
                        <span>{percent == null ? "n/a" : `${percent}%`}</span>
                      </div>
                    </td>
                    <td className="px-5 py-3 text-slate-600">{row.counted}</td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        </div>
      )}
    </div>
  );
}
