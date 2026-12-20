"use client";

import { useCallback, useEffect, useState } from "react";
import { apiFetch } from "@/lib/api";
import { getAccessToken, useActiveOrg } from "@/lib/use-active-org";

interface TaskItem {
  id: string;
  title: string;
  description: string | null;
  priority: string;
  status: string;
  due_at: string | null;
  is_overdue: boolean;
}

export default function TasksPage() {
  const { activeOrgId } = useActiveOrg();
  const [tasks, setTasks] = useState<TaskItem[]>([]);
  const [statusFilter, setStatusFilter] = useState("");
  const [assignedToMe, setAssignedToMe] = useState(false);
  const [overdueOnly, setOverdueOnly] = useState(false);

  const [title, setTitle] = useState("");
  const [priority, setPriority] = useState("NORMAL");
  const [dueAt, setDueAt] = useState("");
  const [error, setError] = useState<string | null>(null);

  const loadTasks = useCallback(async () => {
    if (!activeOrgId) return;
    try {
      const token = await getAccessToken();
      const params = new URLSearchParams();
      if (statusFilter) params.set("status", statusFilter);
      if (assignedToMe) params.set("assigned_to_me", "true");
      if (overdueOnly) params.set("overdue_only", "true");

      const rows = await apiFetch<TaskItem[]>(
        `/v1/organisations/${activeOrgId}/tasks?${params.toString()}`,
        { accessToken: token }
      );
      setTasks(rows);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to load tasks");
    }
  }, [activeOrgId, statusFilter, assignedToMe, overdueOnly]);

  useEffect(() => {
    void loadTasks();
  }, [loadTasks]);

  async function handleCreateTask(e: React.FormEvent) {
    e.preventDefault();
    if (!activeOrgId) {
      setError("Select or create an organisation first.");
      return;
    }
    setError(null);
    try {
      const token = await getAccessToken();
      await apiFetch(`/v1/organisations/${activeOrgId}/tasks`, {
        method: "POST",
        accessToken: token,
        body: JSON.stringify({
          title,
          priority,
          due_at: dueAt ? new Date(dueAt).toISOString() : null,
        }),
      });
      setTitle("");
      setDueAt("");
      await loadTasks();
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to create task");
    }
  }

  async function handleTransition(taskId: string, action: "complete" | "reopen" | "cancel") {
    if (!activeOrgId) return;
    const token = await getAccessToken();
    await apiFetch(`/v1/organisations/${activeOrgId}/tasks/${taskId}/${action}`, {
      method: "POST",
      accessToken: token,
    });
    await loadTasks();
  }

  return (
    <div className="space-y-6">
      <div>
        <h1 className="text-2xl font-semibold text-slate-900">Task Inbox</h1>
        <p className="text-sm text-slate-600">
          Track action items, due dates, and compliance/origin/logistics follow-ups.
        </p>
      </div>

      <form
        onSubmit={handleCreateTask}
        className="grid gap-3 rounded-lg border border-slate-200 bg-white p-5 sm:grid-cols-4"
      >
        <input
          required
          placeholder="Task title *"
          value={title}
          onChange={(e) => setTitle(e.target.value)}
          className="sm:col-span-2 rounded border border-slate-300 px-3 py-2 text-sm"
        />
        <select
          value={priority}
          onChange={(e) => setPriority(e.target.value)}
          className="rounded border border-slate-300 px-3 py-2 text-sm"
        >
          <option value="LOW">LOW</option>
          <option value="NORMAL">NORMAL</option>
          <option value="HIGH">HIGH</option>
          <option value="URGENT">URGENT</option>
        </select>
        <div className="flex gap-2">
          <input
            type="date"
            value={dueAt}
            onChange={(e) => setDueAt(e.target.value)}
            className="flex-1 rounded border border-slate-300 px-2 py-2 text-xs"
          />
          <button
            type="submit"
            className="rounded-md bg-slate-900 px-4 py-2 text-sm font-medium text-white hover:bg-slate-800"
          >
            Add
          </button>
        </div>
        {error && (
          <p className="sm:col-span-4 rounded bg-red-50 px-3 py-2 text-xs text-red-700">
            {error}
          </p>
        )}
      </form>

      <div className="flex flex-wrap items-center gap-4 rounded-lg border border-slate-200 bg-white p-4 text-xs">
        <select
          value={statusFilter}
          onChange={(e) => setStatusFilter(e.target.value)}
          className="rounded border border-slate-300 px-3 py-1.5"
        >
          <option value="">All Statuses</option>
          <option value="OPEN">OPEN</option>
          <option value="IN_PROGRESS">IN_PROGRESS</option>
          <option value="BLOCKED">BLOCKED</option>
          <option value="COMPLETED">COMPLETED</option>
          <option value="CANCELLED">CANCELLED</option>
        </select>
        <label className="inline-flex items-center gap-1.5">
          <input
            type="checkbox"
            checked={assignedToMe}
            onChange={(e) => setAssignedToMe(e.target.checked)}
          />
          Assigned to me
        </label>
        <label className="inline-flex items-center gap-1.5">
          <input
            type="checkbox"
            checked={overdueOnly}
            onChange={(e) => setOverdueOnly(e.target.checked)}
          />
          Overdue only
        </label>
      </div>

      <div className="rounded-lg border border-slate-200 bg-white p-5">
        {tasks.length === 0 ? (
          <p className="text-sm text-slate-500">No tasks found.</p>
        ) : (
          <ul className="divide-y divide-slate-100 text-sm">
            {tasks.map((t) => (
              <li
                key={t.id}
                className="flex flex-wrap items-center justify-between gap-3 py-3"
              >
                <div>
                  <div className="flex items-center gap-2">
                    <span className="rounded bg-slate-100 px-1.5 py-0.5 text-[11px] font-medium">
                      {t.priority}
                    </span>
                    <span className="rounded bg-slate-100 px-1.5 py-0.5 text-[11px]">
                      {t.status}
                    </span>
                    {t.is_overdue && (
                      <span className="rounded bg-red-100 px-1.5 py-0.5 text-[11px] font-medium text-red-700">
                        OVERDUE
                      </span>
                    )}
                    <strong className="text-slate-900">{t.title}</strong>
                  </div>
                  {t.due_at && (
                    <p className="mt-0.5 text-xs text-slate-500">
                      Due: {new Date(t.due_at).toLocaleDateString()}
                    </p>
                  )}
                </div>
                <div className="flex gap-2 text-xs">
                  {t.status !== "COMPLETED" && (
                    <button
                      type="button"
                      onClick={() => handleTransition(t.id, "complete")}
                      className="rounded bg-emerald-700 px-2.5 py-1 text-white"
                    >
                      Complete
                    </button>
                  )}
                  {(t.status === "COMPLETED" || t.status === "CANCELLED") && (
                    <button
                      type="button"
                      onClick={() => handleTransition(t.id, "reopen")}
                      className="rounded border border-slate-300 px-2.5 py-1"
                    >
                      Reopen
                    </button>
                  )}
                </div>
              </li>
            ))}
          </ul>
        )}
      </div>
    </div>
  );
}
