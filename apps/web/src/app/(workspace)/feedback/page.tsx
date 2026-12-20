"use client";

import { useCallback, useEffect, useState } from "react";
import { apiFetch } from "@/lib/api";
import { getAccessToken, useActiveOrg } from "@/lib/use-active-org";

interface FeedbackRow {
  id: string;
  module_name: string;
  category: string;
  severity: string;
  description: string;
  resolution_status: string;
  created_at: string;
}

export default function BetaFeedbackPage() {
  const { activeOrgId } = useActiveOrg();
  const [items, setItems] = useState<FeedbackRow[]>([]);
  const [moduleName, setModuleName] = useState("Trade Projects");
  const [category, setCategory] = useState("WORKFLOW_CONFUSION");
  const [severity, setSeverity] = useState("MEDIUM");
  const [description, setDescription] = useState("");
  const [repro, setRepro] = useState("");
  const [message, setMessage] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  const loadFeedback = useCallback(async () => {
    if (!activeOrgId) return;
    try {
      const token = await getAccessToken();
      const rows = await apiFetch<FeedbackRow[]>(
        `/v1/organisations/${activeOrgId}/feedback`,
        { accessToken: token }
      );
      setItems(rows);
    } catch {
      // ignore if empty
    }
  }, [activeOrgId]);

  useEffect(() => {
    void loadFeedback();
  }, [loadFeedback]);

  async function handleSubmit(e: React.FormEvent) {
    e.preventDefault();
    if (!activeOrgId) return;
    setError(null);
    setMessage(null);
    try {
      const token = await getAccessToken();
      await apiFetch(`/v1/organisations/${activeOrgId}/feedback`, {
        method: "POST",
        accessToken: token,
        body: JSON.stringify({
          module_name: moduleName,
          category,
          severity,
          description,
          reproduction_steps: repro || null,
        }),
      });
      setDescription("");
      setRepro("");
      setMessage("Feedback submitted. Thank you for helping validate TradeBridge.");
      await loadFeedback();
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to submit feedback");
    }
  }

  return (
    <div className="mx-auto max-w-3xl space-y-6">
      <div>
        <h1 className="text-2xl font-semibold text-slate-900 dark:text-slate-100">
          Beta Feedback
        </h1>
        <p className="text-sm text-slate-600 dark:text-slate-400">
          Report bugs, confusing workflows, incorrect trade data, or missing
          features directly to the TradeBridge founding team.
        </p>
      </div>

      {error && (
        <div className="rounded border border-rose-200 bg-rose-50 px-3 py-2 text-xs text-rose-800 dark:border-rose-900 dark:bg-rose-950/40 dark:text-rose-300">
          {error}
        </div>
      )}
      {message && (
        <div className="rounded border border-emerald-200 bg-emerald-50 px-3 py-2 text-xs text-emerald-800 dark:border-emerald-900 dark:bg-emerald-950/40 dark:text-emerald-300">
          {message}
        </div>
      )}

      <form
        onSubmit={handleSubmit}
        className="space-y-4 rounded-lg border border-slate-200 bg-white p-5 text-xs dark:border-slate-800 dark:bg-slate-900"
      >
        <div className="grid gap-3 sm:grid-cols-3">
          <div>
            <label className="block font-medium text-slate-700 dark:text-slate-300">
              Module
            </label>
            <select
              value={moduleName}
              onChange={(e) => setModuleName(e.target.value)}
              className="mt-1 w-full rounded border border-slate-300 bg-white px-2.5 py-1.5 dark:border-slate-700 dark:bg-slate-950"
            >
              <option>Onboarding</option>
              <option>Products</option>
              <option>Trade Intelligence</option>
              <option>Origin & Compliance</option>
              <option>Trade Projects</option>
              <option>Documents</option>
              <option>Shipments</option>
              <option>Other</option>
            </select>
          </div>
          <div>
            <label className="block font-medium text-slate-700 dark:text-slate-300">
              Category
            </label>
            <select
              value={category}
              onChange={(e) => setCategory(e.target.value)}
              className="mt-1 w-full rounded border border-slate-300 bg-white px-2.5 py-1.5 dark:border-slate-700 dark:bg-slate-950"
            >
              <option value="CRITICAL_BLOCKER">Critical Blocker</option>
              <option value="INCORRECT_TRADE_INFO">Incorrect Trade Info</option>
              <option value="WORKFLOW_CONFUSION">Workflow Confusion</option>
              <option value="MISSING_FEATURE">Missing Feature</option>
              <option value="PERFORMANCE_ISSUE">Performance Issue</option>
              <option value="GENERAL_SUGGESTION">General Suggestion</option>
            </select>
          </div>
          <div>
            <label className="block font-medium text-slate-700 dark:text-slate-300">
              Severity
            </label>
            <select
              value={severity}
              onChange={(e) => setSeverity(e.target.value)}
              className="mt-1 w-full rounded border border-slate-300 bg-white px-2.5 py-1.5 dark:border-slate-700 dark:bg-slate-950"
            >
              <option value="LOW">Low</option>
              <option value="MEDIUM">Medium</option>
              <option value="HIGH">High</option>
              <option value="CRITICAL">Critical</option>
            </select>
          </div>
        </div>

        <div>
          <label className="block font-medium text-slate-700 dark:text-slate-300">
            Description
          </label>
          <textarea
            required
            rows={3}
            placeholder="What happened or what was confusing?"
            value={description}
            onChange={(e) => setDescription(e.target.value)}
            className="mt-1 w-full rounded border border-slate-300 bg-white p-2.5 dark:border-slate-700 dark:bg-slate-950"
          />
        </div>

        <div>
          <label className="block font-medium text-slate-700 dark:text-slate-300">
            Steps to Reproduce (optional)
          </label>
          <textarea
            rows={2}
            placeholder="1. Opened project ... 2. Clicked ..."
            value={repro}
            onChange={(e) => setRepro(e.target.value)}
            className="mt-1 w-full rounded border border-slate-300 bg-white p-2.5 dark:border-slate-700 dark:bg-slate-950"
          />
        </div>

        <button
          type="submit"
          className="rounded bg-slate-900 px-4 py-2 font-medium text-white dark:bg-slate-100 dark:text-slate-900"
        >
          Submit Feedback
        </button>
      </form>

      {items.length > 0 && (
        <div className="space-y-2 rounded-lg border border-slate-200 bg-white p-5 text-xs dark:border-slate-800 dark:bg-slate-900">
          <h2 className="font-semibold text-slate-900 dark:text-slate-100">
            Submitted Feedback ({items.length})
          </h2>
          <ul className="divide-y divide-slate-100 dark:divide-slate-800">
            {items.map((f) => (
              <li key={f.id} className="py-2">
                <div className="flex justify-between font-medium">
                  <span>
                    {f.module_name} · {f.category} ({f.severity})
                  </span>
                  <span className="text-slate-500">{f.resolution_status}</span>
                </div>
                <p className="mt-1 text-slate-600 dark:text-slate-400">
                  {f.description}
                </p>
              </li>
            ))}
          </ul>
        </div>
      )}
    </div>
  );
}
