import { useEffect, useState } from "react";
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
  ShieldAlert,
  Upload,
  UserRound,
} from "lucide-react";

const API = import.meta.env.VITE_API_BASE_URL ?? "http://127.0.0.1:8080";

type Role = "supervisor" | "agent";

type CallListItem = {
  call_id: string;
  agent_id: string;
  language: string;
  status: string | null;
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
  transcript: { turns: Turn[]; agent_name: string };
  audit: { status: string; items: Item[] } | null;
};

type Rate = { key: string; pass_rate: number | null; counted: number };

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
      {status === "held" || status === "needs_review" ? <ShieldAlert className="size-3.5" aria-hidden /> : null}
      {label.replaceAll("_", " ")}
    </span>
  );
}

function verdictTone(verdict: string) {
  if (verdict === "pass") return "bg-emerald-50 text-emerald-800";
  if (verdict === "fail") return "bg-rose-50 text-rose-800";
  return "bg-slate-100 text-slate-600";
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
      className={`inline-flex items-center gap-2 rounded-lg px-3 py-2 text-sm font-medium transition ${
        active ? "bg-teal-700 text-white" : "bg-white text-slate-700 ring-1 ring-slate-200 hover:bg-slate-50"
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
  const [role, setRole] = useState<Role | null>(null);
  const [view, setView] = useState<"list" | "upload" | "dashboard">("list");
  const [calls, setCalls] = useState<CallListItem[]>([]);
  const [page, setPage] = useState(1);
  const [detail, setDetail] = useState<Detail | null>(null);
  const [uploadText, setUploadText] = useState("");
  const [uploadResult, setUploadResult] = useState("");
  const [stats, setStats] = useState<{ items: Rate[]; agents: Rate[]; days: Rate[] } | null>(null);
  const [error, setError] = useState("");

  async function login(event: FormEvent) {
    event.preventDefault();
    try {
      const response = await fetch(`${API}/login`, {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({ username, password }),
      });
      const body = await response.json().catch(() => ({}));
      if (response.status !== 200) {
        setError("Login failed");
        return;
      }
      setToken(body.token);
      setRole(body.role);
      setPassword("");
      setError("");
    } catch {
      setError("Login failed");
    }
  }

  async function logout() {
    if (token) {
      await api("/logout", token, { method: "POST" }).catch(() => undefined);
    }
    setToken("");
    setRole(null);
    setDetail(null);
  }

  useEffect(() => {
    if (!token) return;
    api(`/calls?page=${page}&page_size=20`, token).then((result) => {
      if (result.status === 200) setCalls(result.body.calls ?? []);
    });
    const callId = new URLSearchParams(window.location.search).get("call");
    if (callId) openCall(callId);
  }, [token, view, page]);

  async function openCall(callId: string) {
    const result = await api(`/calls/${callId}`, token);
    if (result.status === 200) {
      setDetail(result.body);
      setError("");
    } else setError("Call not found");
  }

  function describeUpload(status: number, body: Record<string, unknown>) {
    const rows = Array.isArray(body.results) ? body.results as Record<string, unknown>[] : [body];
    return rows.map((row) => {
      const callId = String(row.call_id ?? "");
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
    const result = await api("/calls", token, { method: "POST", body: uploadText });
    setUploadResult(describeUpload(result.status, result.body));
  }

  async function loadStats() {
    const [items, agents, days] = await Promise.all([
      api("/stats/items", token),
      api("/stats/agents", token),
      api("/stats/days", token),
    ]);
    setStats({
      items: items.body.items ?? [],
      agents: agents.body.agents ?? [],
      days: days.body.days ?? [],
    });
    setDetail(null);
    setView("dashboard");
  }

  if (!token || !role) {
    return (
      <main className="flex min-h-screen items-center justify-center px-4 py-10">
        <form className="w-full max-w-md rounded-2xl bg-white p-8 shadow-sm ring-1 ring-slate-200" onSubmit={login}>
          <div className="mb-6 flex items-center gap-3">
            <span className="flex size-11 items-center justify-center rounded-xl bg-teal-700 text-white">
              <ClipboardCheck className="size-6" aria-hidden />
            </span>
            <div>
              <h1 className="text-xl font-semibold tracking-tight">Call Audit</h1>
              <p className="text-sm text-slate-500">Sign in with your username and password.</p>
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
            className="inline-flex w-full items-center justify-center gap-2 rounded-lg bg-teal-700 px-4 py-2.5 text-sm font-medium text-white hover:bg-teal-800"
          >
            <LogIn className="size-4" aria-hidden />
            Login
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

  const evidence = new Set(
    detail?.audit?.items.flatMap((item) => item.evidence) ?? [],
  );

  return (
    <div className="min-h-screen">
      <header className="border-b border-slate-200 bg-white">
        <div className="mx-auto flex max-w-6xl flex-col gap-4 px-4 py-4 sm:flex-row sm:items-center sm:justify-between">
          <div className="flex items-center gap-3">
            <span className="flex size-10 items-center justify-center rounded-xl bg-teal-700 text-white">
              <ClipboardCheck className="size-5" aria-hidden />
            </span>
            <div>
              <h1 className="text-lg font-semibold tracking-tight">Call Audit</h1>
              <p className="flex items-center gap-1.5 text-sm text-slate-500">
                <UserRound className="size-3.5" aria-hidden />
                Signed in as {role}
              </p>
            </div>
          </div>
          <nav className="flex flex-wrap gap-2">
            <NavButton
              active={view === "list"}
              onClick={() => { setView("list"); setDetail(null); }}
              icon={<List className="size-4" aria-hidden />}
            >
              Calls
            </NavButton>
            <NavButton
              active={view === "upload"}
              onClick={() => { setView("upload"); setDetail(null); }}
              icon={<Upload className="size-4" aria-hidden />}
            >
              Upload
            </NavButton>
            <NavButton
              active={view === "dashboard"}
              onClick={loadStats}
              icon={<LayoutDashboard className="size-4" aria-hidden />}
            >
              Dashboard
            </NavButton>
            <button
              type="button"
              onClick={() => { void logout(); }}
              className="inline-flex items-center gap-2 rounded-lg px-3 py-2 text-sm font-medium text-slate-600 ring-1 ring-slate-200 hover:bg-slate-50"
            >
              <LogOut className="size-4" aria-hidden />
              Logout
            </button>
          </nav>
        </div>
      </header>

      <main className="mx-auto max-w-6xl px-4 py-6">
        {view === "list" && !detail && (
          <section className="overflow-hidden rounded-2xl bg-white shadow-sm ring-1 ring-slate-200">
            <div className="flex items-center justify-between border-b border-slate-100 px-5 py-4">
              <h2 className="flex items-center gap-2 text-base font-semibold">
                <Phone className="size-4 text-teal-700" aria-hidden />
                Calls
              </h2>
              <p className="text-sm text-slate-500">{calls.length} on this page</p>
            </div>
            {calls.length === 0 ? (
              <p className="px-5 py-10 text-center text-sm text-slate-500">No calls on this page.</p>
            ) : (
              <>
                <div className="divide-y divide-slate-100 md:hidden">
                  {calls.map((call) => (
                    <button
                      key={call.call_id}
                      type="button"
                      onClick={() => openCall(call.call_id)}
                      className="flex w-full items-start justify-between gap-3 px-5 py-3 text-left hover:bg-slate-50"
                    >
                      <span>
                        <span className="block font-medium text-teal-800">{call.call_id}</span>
                        <span className="mt-1 flex flex-wrap gap-3 text-xs text-slate-500">
                          <span className="inline-flex items-center gap-1">
                            <UserRound className="size-3.5" aria-hidden />
                            {call.agent_id}
                          </span>
                          <span className="inline-flex items-center gap-1">
                            <Languages className="size-3.5" aria-hidden />
                            {call.language}
                          </span>
                        </span>
                      </span>
                      <StatusBadge status={call.status} />
                    </button>
                  ))}
                </div>
                <div className="hidden overflow-x-auto md:block">
                  <table className="w-full min-w-[36rem] text-left text-sm">
                    <thead className="bg-slate-50 text-xs uppercase tracking-wide text-slate-500">
                      <tr>
                        <th className="px-5 py-3 font-medium">Call</th>
                        <th className="px-5 py-3 font-medium">Agent</th>
                        <th className="px-5 py-3 font-medium">Language</th>
                        <th className="px-5 py-3 font-medium">Status</th>
                      </tr>
                    </thead>
                    <tbody>
                      {calls.map((call) => (
                        <tr key={call.call_id} className="border-t border-slate-100 hover:bg-slate-50">
                          <td className="px-5 py-3">
                            <button
                              type="button"
                              className="font-medium text-teal-800 hover:underline"
                              onClick={() => openCall(call.call_id)}
                            >
                              {call.call_id}
                            </button>
                          </td>
                          <td className="px-5 py-3 text-slate-700">
                            <span className="inline-flex items-center gap-1.5">
                              <UserRound className="size-3.5 text-slate-400" aria-hidden />
                              {call.agent_id}
                            </span>
                          </td>
                          <td className="px-5 py-3 text-slate-700">
                            <span className="inline-flex items-center gap-1.5">
                              <Languages className="size-3.5 text-slate-400" aria-hidden />
                              {call.language}
                            </span>
                          </td>
                          <td className="px-5 py-3"><StatusBadge status={call.status} /></td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              </>
            )}
            <div className="flex items-center justify-between border-t border-slate-100 px-5 py-3">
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
                    return (
                      <p
                        key={turn.n}
                        className={`rounded-xl px-3 py-2 text-sm leading-6 ${
                          marked ? "bg-amber-50 ring-1 ring-amber-200" : "bg-slate-50"
                        }`}
                      >
                        <span className="mr-2 font-medium text-slate-500">{turn.n}.</span>
                        <span className="mr-2 text-xs font-semibold uppercase tracking-wide text-slate-500">{turn.speaker}</span>
                        {turn.text}
                        {marked ? <span className="ml-2 text-xs font-medium text-amber-800">evidence</span> : null}
                      </p>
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
                      <p className="mt-1 text-xs text-slate-500">Evidence {item.evidence.join(", ") || "none"}</p>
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

        {view === "upload" && !detail && (
          <form className="rounded-2xl bg-white p-5 shadow-sm ring-1 ring-slate-200 sm:p-6" onSubmit={upload}>
            <h2 className="mb-1 flex items-center gap-2 text-base font-semibold">
              <Upload className="size-4 text-teal-700" aria-hidden />
              Upload calls
            </h2>
            <p className="mb-4 text-sm text-slate-500">Paste one call, or an array of calls. A JSON file fills the same box.</p>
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
              className="inline-flex items-center gap-2 rounded-lg bg-teal-700 px-4 py-2.5 text-sm font-medium text-white hover:bg-teal-800"
            >
              <Upload className="size-4" aria-hidden />
              Upload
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

        {view === "dashboard" && stats && !detail && (
          <section className="space-y-4">
            <h2 className="flex items-center gap-2 text-base font-semibold">
              <LayoutDashboard className="size-4 text-teal-700" aria-hidden />
              Pass rate
            </h2>
            <RateTable title="By item" rows={stats.items} />
            <RateTable title="By agent" rows={stats.agents} />
            <RateTable title="By day" rows={stats.days} />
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
                <th className="px-5 py-3 font-medium">Key</th>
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
                          <div
                            className="h-full rounded-full bg-teal-600"
                            style={{ width: `${percent ?? 0}%` }}
                          />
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
