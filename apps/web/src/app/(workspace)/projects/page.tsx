"use client";

import { useCallback, useEffect, useState } from "react";
import Link from "next/link";
import { apiFetch } from "@/lib/api";
import { getAccessToken, useActiveOrg } from "@/lib/use-active-org";

interface TradeProject {
  id: string;
  project_reference: string | null;
  title: string;
  project_type: string;
  trade_direction: string;
  destination_country: string | null;
  status: string;
  updated_at: string;
}

export default function ProjectsPage() {
  const { activeOrgId } = useActiveOrg();
  const [projects, setProjects] = useState<TradeProject[]>([]);
  const [search, setSearch] = useState("");
  const [statusFilter, setStatusFilter] = useState("");

  const [title, setTitle] = useState("");
  const [projectRef, setProjectRef] = useState("");
  const [direction, setDirection] = useState<"IN_TO_EU" | "EU_TO_IN">("IN_TO_EU");
  const [destination, setDestination] = useState("DE");
  const [error, setError] = useState<string | null>(null);
  const [submitting, setSubmitting] = useState(false);

  const loadProjects = useCallback(async () => {
    if (!activeOrgId) return;
    try {
      const token = await getAccessToken();
      const params = new URLSearchParams();
      if (search.trim()) params.set("search", search.trim());
      if (statusFilter) params.set("status", statusFilter);

      const rows = await apiFetch<TradeProject[]>(
        `/v1/organisations/${activeOrgId}/trade-projects?${params.toString()}`,
        { accessToken: token }
      );
      setProjects(rows);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to load projects");
    }
  }, [activeOrgId, search, statusFilter]);

  useEffect(() => {
    void loadProjects();
  }, [loadProjects]);

  async function handleCreate(e: React.FormEvent) {
    e.preventDefault();
    if (!activeOrgId) {
      setError("Select or create an organisation first.");
      return;
    }
    setError(null);
    setSubmitting(true);
    try {
      const token = await getAccessToken();
      await apiFetch(`/v1/organisations/${activeOrgId}/trade-projects`, {
        method: "POST",
        accessToken: token,
        body: JSON.stringify({
          project_reference: projectRef || null,
          title,
          trade_direction: direction,
          destination_country: destination,
        }),
      });
      setTitle("");
      setProjectRef("");
      await loadProjects();
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to create project");
    } finally {
      setSubmitting(false);
    }
  }

  return (
    <div className="space-y-6">
      <div>
        <h1 className="text-2xl font-semibold text-slate-900">
          Trade Projects
        </h1>
        <p className="text-sm text-slate-600">
          Manage sourcing and export transactions, RFQs, supplier quotations, side-by-side comparison, and Purchase Orders.
        </p>
      </div>

      <form
        onSubmit={handleCreate}
        className="grid gap-3 rounded-lg border border-slate-200 bg-white p-5 sm:grid-cols-5"
      >
        <input
          placeholder="Reference (e.g. PRJ-2026-01)"
          value={projectRef}
          onChange={(e) => setProjectRef(e.target.value)}
          className="rounded border border-slate-300 px-3 py-2 text-sm"
        />
        <input
          required
          placeholder="Project Title *"
          value={title}
          onChange={(e) => setTitle(e.target.value)}
          className="sm:col-span-2 rounded border border-slate-300 px-3 py-2 text-sm"
        />
        <select
          value={direction}
          onChange={(e) =>
            setDirection(e.target.value as "IN_TO_EU" | "EU_TO_IN")
          }
          className="rounded border border-slate-300 px-3 py-2 text-sm"
        >
          <option value="IN_TO_EU">India → EU</option>
          <option value="EU_TO_IN">EU → India</option>
        </select>
        <div className="flex gap-2">
          <input
            maxLength={2}
            value={destination}
            onChange={(e) => setDestination(e.target.value.toUpperCase())}
            className="w-16 rounded border border-slate-300 px-2 py-2 text-sm"
          />
          <button
            type="submit"
            disabled={submitting}
            className="flex-1 rounded-md bg-slate-900 px-3 py-2 text-sm font-medium text-white hover:bg-slate-800 disabled:opacity-50"
          >
            {submitting ? "..." : "Create"}
          </button>
        </div>
        {error && (
          <p className="sm:col-span-5 rounded bg-red-50 px-3 py-2 text-xs text-red-700">
            {error}
          </p>
        )}
      </form>

      <div className="grid gap-3 rounded-lg border border-slate-200 bg-white p-4 sm:grid-cols-2">
        <input
          value={search}
          onChange={(e) => setSearch(e.target.value)}
          placeholder="Search project title or reference..."
          className="rounded border border-slate-300 px-3 py-2 text-sm"
        />
        <select
          value={statusFilter}
          onChange={(e) => setStatusFilter(e.target.value)}
          className="rounded border border-slate-300 px-3 py-2 text-sm"
        >
          <option value="">All Statuses</option>
          <option value="DRAFT">DRAFT</option>
          <option value="OPEN">OPEN</option>
          <option value="QUOTATIONS_RECEIVED">QUOTATIONS_RECEIVED</option>
          <option value="AWARDED">AWARDED</option>
          <option value="ORDER_CREATED">ORDER_CREATED</option>
          <option value="COMPLETED">COMPLETED</option>
        </select>
      </div>

      <div className="rounded-lg border border-slate-200 bg-white p-5">
        {projects.length === 0 ? (
          <p className="text-sm text-slate-500">No trade projects yet.</p>
        ) : (
          <table className="w-full text-left text-sm">
            <thead className="border-b border-slate-200 text-xs text-slate-500">
              <tr>
                <th className="py-2">Project</th>
                <th className="py-2">Reference</th>
                <th className="py-2">Direction</th>
                <th className="py-2">Dest</th>
                <th className="py-2">Status</th>
                <th className="py-2">Updated</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-slate-100">
              {projects.map((p) => (
                <tr key={p.id}>
                  <td className="py-2.5 font-medium text-slate-900">
                    <Link href={`/projects/${p.id}`} className="hover:underline">
                      {p.title}
                    </Link>
                  </td>
                  <td className="py-2.5 text-xs text-slate-600">
                    {p.project_reference ?? "—"}
                  </td>
                  <td className="py-2.5 text-xs text-slate-600">
                    {p.trade_direction}
                  </td>
                  <td className="py-2.5 text-xs text-slate-600">
                    {p.destination_country ?? "—"}
                  </td>
                  <td className="py-2.5">
                    <span className="rounded bg-slate-100 px-2 py-0.5 text-xs">
                      {p.status}
                    </span>
                  </td>
                  <td className="py-2.5 text-xs text-slate-500">
                    {new Date(p.updated_at).toLocaleDateString()}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </div>
    </div>
  );
}
