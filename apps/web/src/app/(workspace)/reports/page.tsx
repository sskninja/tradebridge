"use client";

import { useCallback, useEffect, useState } from "react";
import { apiFetch, getApiBaseUrl } from "@/lib/api";
import { getAccessToken, useActiveOrg } from "@/lib/use-active-org";

interface ReportData {
  report_type: string;
  headers: string[];
  rows: string[][];
}

const REPORT_TYPES = [
  { value: "projects", label: "Trade Projects Report" },
  { value: "purchase-orders", label: "Purchase Order Report" },
  { value: "shipments", label: "Shipment Performance Report" },
  { value: "documents", label: "Document Status Report" },
];

export default function ReportsPage() {
  const { activeOrgId } = useActiveOrg();
  const [reportType, setReportType] = useState("projects");
  const [report, setReport] = useState<ReportData | null>(null);
  const [error, setError] = useState<string | null>(null);

  const loadReport = useCallback(async () => {
    if (!activeOrgId) return;
    setError(null);
    try {
      const token = await getAccessToken();
      const data = await apiFetch<ReportData>(
        `/v1/organisations/${activeOrgId}/reports/${reportType}`,
        { accessToken: token }
      );
      setReport(data);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to load report");
    }
  }, [activeOrgId, reportType]);

  useEffect(() => {
    void loadReport();
  }, [loadReport]);

  async function handleExportCsv() {
    if (!activeOrgId) return;
    const token = await getAccessToken();
    const res = await fetch(
      `${getApiBaseUrl()}/v1/organisations/${activeOrgId}/reports/${reportType}/export`,
      {
        headers: token ? { Authorization: `Bearer ${token}` } : {},
      }
    );
    if (!res.ok) {
      setError("CSV export failed");
      return;
    }
    const blob = await res.blob();
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = `${reportType}-report.csv`;
    a.click();
    URL.revokeObjectURL(url);
  }

  return (
    <div className="space-y-6">
      <div className="flex flex-wrap items-center justify-between gap-4">
        <div>
          <h1 className="text-2xl font-semibold text-slate-900">
            Reports & Analytics
          </h1>
          <p className="text-sm text-slate-600">
            Inspect live trade records and export formula-safe CSV reports.
          </p>
        </div>
        <div className="flex gap-2">
          <select
            value={reportType}
            onChange={(e) => setReportType(e.target.value)}
            className="rounded-md border border-slate-300 bg-white px-3 py-2 text-sm"
          >
            {REPORT_TYPES.map((r) => (
              <option key={r.value} value={r.value}>
                {r.label}
              </option>
            ))}
          </select>
          <button
            type="button"
            onClick={handleExportCsv}
            className="rounded-md bg-slate-900 px-4 py-2 text-sm font-medium text-white hover:bg-slate-800"
          >
            Export CSV
          </button>
        </div>
      </div>

      {error && (
        <p className="rounded bg-red-50 px-4 py-2 text-xs text-red-700">
          {error}
        </p>
      )}

      <div className="rounded-lg border border-slate-200 bg-white p-5">
        {!report || report.rows.length === 0 ? (
          <p className="text-sm text-slate-500">
            No records available for this report yet.
          </p>
        ) : (
          <table className="w-full text-left text-sm">
            <thead className="border-b border-slate-200 text-xs text-slate-500">
              <tr>
                {report.headers.map((h) => (
                  <th key={h} className="py-2">
                    {h}
                  </th>
                ))}
              </tr>
            </thead>
            <tbody className="divide-y divide-slate-100">
              {report.rows.map((row, i) => (
                <tr key={i}>
                  {row.map((cell, j) => (
                    <td key={j} className="py-2 text-xs text-slate-700">
                      {cell || "—"}
                    </td>
                  ))}
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </div>
    </div>
  );
}
