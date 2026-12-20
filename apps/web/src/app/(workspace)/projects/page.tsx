"use client";

import { useCallback, useEffect, useState } from "react";
import { apiFetch } from "@/lib/api";
import { getAccessToken, useActiveOrg } from "@/lib/use-active-org";

interface TradeProject {
  id: string;
  title: string;
  trade_direction: string;
  destination_country: string;
  status: string;
}

export default function ProjectsPage() {
  const { orgs, activeOrgId, setActiveOrgId } = useActiveOrg();
  const [projects, setProjects] = useState<TradeProject[]>([]);
  const [title, setTitle] = useState("");
  const [direction, setDirection] = useState<"IN_TO_EU" | "EU_TO_IN">("IN_TO_EU");
  const [destination, setDestination] = useState("DE");
  const [error, setError] = useState<string | null>(null);
  const [submitting, setSubmitting] = useState(false);

  const loadProjects = useCallback(async () => {
    if (!activeOrgId) return;
    try {
      const token = await getAccessToken();
      const rows = await apiFetch<TradeProject[]>(
        `/api/v1/organisations/${activeOrgId}/projects`,
        { accessToken: token }
      );
      setProjects(rows);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to load projects");
    }
  }, [activeOrgId]);

  useEffect(() => {
    void loadProjects();
  }, [loadProjects]);

  async function handleCreateProject(e: React.FormEvent) {
    e.preventDefault();
    if (!activeOrgId) {
      setError("Create or select an organisation in Settings first.");
      return;
    }
    setError(null);
    setSubmitting(true);
    try {
      const token = await getAccessToken();
      await apiFetch(`/api/v1/organisations/${activeOrgId}/projects`, {
        method: "POST",
        accessToken: token,
        body: JSON.stringify({
          title,
          trade_direction: direction,
          destination_country: destination,
        }),
      });
      setTitle("");
      await loadProjects();
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to create project");
    } finally {
      setSubmitting(false);
    }
  }

  return (
    <div className="space-y-6">
      <div className="flex flex-wrap items-center justify-between gap-4">
        <div>
          <h1 className="text-2xl font-semibold text-slate-900">
            Trade Projects
          </h1>
          <p className="text-sm text-slate-600">
            Collaborate between Indian exporters and EU importers on orders, documents, and shipment milestones.
          </p>
        </div>
        {orgs.length > 0 && (
          <select
            value={activeOrgId}
            onChange={(e) => setActiveOrgId(e.target.value)}
            className="rounded-md border border-slate-300 bg-white px-3 py-1.5 text-sm"
          >
            {orgs.map((o) => (
              <option key={o.id} value={o.id}>
                {o.name}
              </option>
            ))}
          </select>
        )}
      </div>

      <form
        onSubmit={handleCreateProject}
        className="grid gap-4 rounded-lg border border-slate-200 bg-white p-5 sm:grid-cols-4"
      >
        <div className="sm:col-span-2">
          <label className="block text-xs font-medium text-slate-700">
            Project Title
          </label>
          <input
            type="text"
            required
            value={title}
            onChange={(e) => setTitle(e.target.value)}
            placeholder="e.g. SS27 Cotton Tees — Hamburg Importer"
            className="mt-1 w-full rounded-md border border-slate-300 px-3 py-2 text-sm"
          />
        </div>
        <div>
          <label className="block text-xs font-medium text-slate-700">
            Direction
          </label>
          <select
            value={direction}
            onChange={(e) =>
              setDirection(e.target.value as "IN_TO_EU" | "EU_TO_IN")
            }
            className="mt-1 w-full rounded-md border border-slate-300 px-3 py-2 text-sm"
          >
            <option value="IN_TO_EU">India → EU</option>
            <option value="EU_TO_IN">EU → India</option>
          </select>
        </div>
        <div className="flex items-end gap-2">
          <div className="w-20">
            <label className="block text-xs font-medium text-slate-700">
              Dest.
            </label>
            <input
              type="text"
              maxLength={2}
              required
              value={destination}
              onChange={(e) => setDestination(e.target.value.toUpperCase())}
              className="mt-1 w-full rounded-md border border-slate-300 px-2 py-2 text-sm"
            />
          </div>
          <button
            type="submit"
            disabled={submitting}
            className="flex-1 rounded-md bg-slate-900 px-3 py-2 text-sm font-medium text-white hover:bg-slate-800 disabled:opacity-50"
          >
            {submitting ? "Creating..." : "Create"}
          </button>
        </div>
        {error && (
          <p className="sm:col-span-4 rounded-md bg-red-50 px-3 py-2 text-xs text-red-700">
            {error}
          </p>
        )}
      </form>

      <div className="rounded-lg border border-slate-200 bg-white p-5">
        <h2 className="text-sm font-semibold text-slate-900">Active Projects</h2>
        {projects.length === 0 ? (
          <p className="mt-3 text-sm text-slate-500">
            No trade projects yet.
          </p>
        ) : (
          <table className="mt-3 w-full text-left text-sm">
            <thead className="border-b border-slate-200 text-xs text-slate-500">
              <tr>
                <th className="py-2">Title</th>
                <th className="py-2">Direction</th>
                <th className="py-2">Destination</th>
                <th className="py-2">Status</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-slate-100">
              {projects.map((p) => (
                <tr key={p.id}>
                  <td className="py-2 font-medium text-slate-900">{p.title}</td>
                  <td className="py-2 text-slate-600">{p.trade_direction}</td>
                  <td className="py-2 text-slate-600">{p.destination_country}</td>
                  <td className="py-2">
                    <span className="rounded bg-slate-100 px-2 py-0.5 text-xs font-medium text-slate-700">
                      {p.status}
                    </span>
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
