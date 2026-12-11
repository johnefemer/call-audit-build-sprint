import { useEffect, useState } from "react";
import type { FormEvent } from "react";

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

export function App() {
  const [token, setToken] = useState("");
  const [draft, setDraft] = useState("");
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
    const result = await api("/me", draft);
    if (result.status !== 200) {
      setError("Login failed");
      return;
    }
    setToken(draft);
    setRole(result.body.role);
    setError("");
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
    if (result.status === 200) setDetail(result.body);
    else setError("Call not found");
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
    setView("dashboard");
  }

  if (!token || !role) {
    return (
      <main>
        <h1>Call Audit</h1>
        <form className="card" onSubmit={login}>
          <label>
            Token
            <input value={draft} onChange={(event) => setDraft(event.target.value)} />
          </label>
          <button type="submit">Login</button>
          {error && <p>{error}</p>}
        </form>
      </main>
    );
  }

  const evidence = new Set(
    detail?.audit?.items.flatMap((item) => item.evidence) ?? [],
  );

  return (
    <main>
      <h1>Call Audit</h1>
      <p>Signed in as {role}</p>
      <nav>
        <button type="button" onClick={() => { setView("list"); setDetail(null); }}>Calls</button>
        <button type="button" onClick={() => setView("upload")}>Upload</button>
        <button type="button" onClick={loadStats}>Dashboard</button>
        <button type="button" onClick={() => { setToken(""); setRole(null); }}>Logout</button>
      </nav>

      {view === "list" && !detail && (
        <table>
          <thead>
            <tr><th>Call</th><th>Agent</th><th>Language</th><th>Status</th></tr>
          </thead>
          <tbody>
            {calls.map((call) => (
              <tr key={call.call_id}>
                <td><button type="button" onClick={() => openCall(call.call_id)}>{call.call_id}</button></td>
                <td>{call.agent_id}</td>
                <td>{call.language}</td>
                <td>{call.status ?? "none"}</td>
              </tr>
            ))}
          </tbody>
        </table>
      )}

      {view === "list" && !detail && (
        <p>
          <button type="button" disabled={page <= 1} onClick={() => setPage(page - 1)}>Previous</button>
          <span> Page {page} </span>
          <button type="button" disabled={calls.length < 20} onClick={() => setPage(page + 1)}>Next</button>
        </p>
      )}

      {detail && (
        <section className="card">
          <button type="button" onClick={() => setDetail(null)}>Back</button>
          <h2>{detail.call_id}</h2>
          <p>Agent {detail.agent_id}</p>
          {detail.transcript.turns.map((turn) => (
            <p key={turn.n} className={evidence.has(turn.n) ? "evidence" : undefined}>
              {turn.n}. {turn.speaker}: {turn.text}
            </p>
          ))}
          <h3>Audit {detail.audit?.status ?? "none"}</h3>
          <ul>
            {(detail.audit?.items ?? []).map((item) => (
              <li key={item.item}>
                {item.item}: {item.verdict}. {item.reason} Evidence {item.evidence.join(", ") || "none"}
              </li>
            ))}
          </ul>
        </section>
      )}

      {view === "upload" && (
        <form className="card" onSubmit={upload}>
          <input
            type="file"
            accept="application/json,.json"
            onChange={(event) => {
              const file = event.target.files?.[0];
              if (!file) return;
              file.text().then(setUploadText);
            }}
          />
          <textarea rows={12} cols={70} value={uploadText} onChange={(event) => setUploadText(event.target.value)} />
          <button type="submit">Upload</button>
          {uploadResult && <pre>{uploadResult}</pre>}
        </form>
      )}

      {view === "dashboard" && stats && (
        <section className="card">
          <h2>Pass rate</h2>
          <RateTable title="By item" rows={stats.items} />
          <RateTable title="By agent" rows={stats.agents} />
          <RateTable title="By day" rows={stats.days} />
        </section>
      )}
      {error && <p>{error}</p>}
    </main>
  );
}

function RateTable({ title, rows }: { title: string; rows: Rate[] }) {
  return (
    <>
      <h3>{title}</h3>
      <table>
        <thead><tr><th>Key</th><th>Pass rate</th><th>Counted</th></tr></thead>
        <tbody>
          {rows.map((row) => (
            <tr key={row.key}>
              <td>{row.key}</td>
              <td>{row.pass_rate == null ? "n/a" : `${Math.round(row.pass_rate * 100)}%`}</td>
              <td>{row.counted}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </>
  );
}
