"use client";

import { useCallback, useEffect, useState } from "react";
import Link from "next/link";
import { apiFetch } from "@/lib/api";
import { getAccessToken } from "@/lib/use-active-org";

interface NotificationItem {
  id: string;
  notification_type: string;
  title: string;
  message: string;
  severity: string;
  action_url: string | null;
  read_at: string | null;
  created_at: string;
}

interface NotificationPrefs {
  important_in_app: boolean;
  routine_in_app: boolean;
  email_enabled: boolean;
  task_assignments: boolean;
  shipment_alerts: boolean;
  rfq_quotation_alerts: boolean;
}

export default function NotificationsPage() {
  const [items, setItems] = useState<NotificationItem[]>([]);
  const [unreadCount, setUnreadCount] = useState(0);
  const [unreadOnly, setUnreadOnly] = useState(false);
  const [prefs, setPrefs] = useState<NotificationPrefs | null>(null);
  const [error, setError] = useState<string | null>(null);

  const loadAll = useCallback(async () => {
    try {
      const token = await getAccessToken();
      if (!token) return;
      const [list, countRes, prefRes] = await Promise.all([
        apiFetch<NotificationItem[]>(
          `/v1/notifications?unread_only=${unreadOnly}`,
          { accessToken: token }
        ).catch(() => []),
        apiFetch<{ unread_count: number }>("/v1/notifications/unread-count", {
          accessToken: token,
        }).catch(() => ({ unread_count: 0 })),
        apiFetch<NotificationPrefs>("/v1/notification-preferences", {
          accessToken: token,
        }).catch(() => null),
      ]);
      setItems(list);
      setUnreadCount(countRes.unread_count);
      setPrefs(prefRes);
    } catch (err) {
      setError(
        err instanceof Error ? err.message : "Failed to load notifications"
      );
    }
  }, [unreadOnly]);

  useEffect(() => {
    void loadAll();
  }, [loadAll]);

  async function toggleRead(id: string, currentlyRead: boolean) {
    const token = await getAccessToken();
    await apiFetch(
      `/v1/notifications/${id}/${currentlyRead ? "unread" : "read"}`,
      { method: "POST", accessToken: token }
    );
    await loadAll();
  }

  async function handleMarkAllRead() {
    const token = await getAccessToken();
    await apiFetch("/v1/notifications/read-all", {
      method: "POST",
      accessToken: token,
    });
    await loadAll();
  }

  async function handlePrefChange(key: keyof NotificationPrefs, val: boolean) {
    if (!prefs) return;
    const token = await getAccessToken();
    const updated = await apiFetch<NotificationPrefs>(
      "/v1/notification-preferences",
      {
        method: "PATCH",
        accessToken: token,
        body: JSON.stringify({ [key]: val }),
      }
    );
    setPrefs(updated);
  }

  return (
    <div className="space-y-6">
      <div className="flex flex-wrap items-center justify-between gap-4">
        <div>
          <h1 className="text-2xl font-semibold text-slate-900">
            Notifications ({unreadCount} unread)
          </h1>
          <p className="text-sm text-slate-600">
            Actionable trade alerts, reminders, and workflow updates.
          </p>
        </div>
        <div className="flex items-center gap-3">
          <label className="inline-flex items-center gap-1.5 text-xs">
            <input
              type="checkbox"
              checked={unreadOnly}
              onChange={(e) => setUnreadOnly(e.target.checked)}
            />
            Unread only
          </label>
          <button
            type="button"
            onClick={handleMarkAllRead}
            className="rounded border border-slate-300 px-3 py-1.5 text-xs font-medium"
          >
            Mark all read
          </button>
        </div>
      </div>

      {error && (
        <p className="rounded bg-red-50 px-4 py-2 text-xs text-red-700">
          {error}
        </p>
      )}

      <div className="rounded-lg border border-slate-200 bg-white p-5">
        {items.length === 0 ? (
          <p className="text-sm text-slate-500">No notifications.</p>
        ) : (
          <ul className="divide-y divide-slate-100 text-sm">
            {items.map((n) => (
              <li
                key={n.id}
                className="flex flex-wrap items-center justify-between gap-3 py-3"
              >
                <div>
                  <div className="flex items-center gap-2">
                    <span className="rounded bg-slate-100 px-1.5 py-0.5 text-[11px] font-medium">
                      {n.severity}
                    </span>
                    <strong className={n.read_at ? "text-slate-600" : "text-slate-900"}>
                      {n.title}
                    </strong>
                  </div>
                  <p className="mt-0.5 text-xs text-slate-600">{n.message}</p>
                  {n.action_url && (
                    <Link
                      href={n.action_url}
                      className="mt-1 inline-block text-xs underline"
                    >
                      Open record
                    </Link>
                  )}
                </div>
                <button
                  type="button"
                  onClick={() => toggleRead(n.id, Boolean(n.read_at))}
                  className="rounded border border-slate-300 px-2.5 py-1 text-xs"
                >
                  {n.read_at ? "Mark unread" : "Mark read"}
                </button>
              </li>
            ))}
          </ul>
        )}
      </div>

      {prefs && (
        <div className="space-y-3 rounded-lg border border-slate-200 bg-white p-5">
          <h2 className="text-sm font-semibold text-slate-900">
            Notification Preferences
          </h2>
          <div className="grid gap-2 text-xs sm:grid-cols-3">
            {(
              [
                ["important_in_app", "Important in-app alerts"],
                ["routine_in_app", "Routine in-app alerts"],
                ["task_assignments", "Task assignments"],
                ["shipment_alerts", "Shipment alerts"],
                ["rfq_quotation_alerts", "RFQ & quotation alerts"],
                ["email_enabled", "Email delivery (when configured)"],
              ] as const
            ).map(([key, label]) => (
              <label key={key} className="inline-flex items-center gap-2">
                <input
                  type="checkbox"
                  checked={prefs[key]}
                  onChange={(e) => handlePrefChange(key, e.target.checked)}
                />
                {label}
              </label>
            ))}
          </div>
        </div>
      )}
    </div>
  );
}
