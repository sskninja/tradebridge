"use client";

import { useCallback, useEffect, useState } from "react";
import { apiFetch } from "@/lib/api";
import { getAccessToken } from "@/lib/use-active-org";

interface OfficialSource {
  id: string;
  source_name: string;
  publishing_authority: string;
  source_category: string;
  official_url: string;
  jurisdiction: string;
  country_or_bloc: string;
  publication_date: string | null;
  effective_from: string | null;
  last_verified_at: string | null;
  verification_status: string;
}

interface ImportJob {
  id: string;
  dataset_category: string;
  source_format: string;
  filename: string | null;
  status: string;
  total_rows: number;
  valid_rows: number;
  invalid_rows: number;
  duplicate_rows: number;
  created_at: string;
}

interface ImportErrorRow {
  id: string;
  row_number: number;
  field_name: string | null;
  error_code: string;
  error_message: string;
}

export default function DataGovernancePage() {
  const [sources, setSources] = useState<OfficialSource[]>([]);
  const [jobs, setJobs] = useState<ImportJob[]>([]);
  const [previewErrors, setPreviewErrors] = useState<ImportErrorRow[]>([]);
  const [adminError, setAdminError] = useState<string | null>(null);
  const [statusMsg, setStatusMsg] = useState<string | null>(null);

  const [csvPayload, setCsvPayload] = useState(
    "classification_system,classification_code,origin_country,destination_country,rate_type,mfn_rate_bps,effective_from,effective_to\nEU_CN,61091000,IN,DE,MFN,1200,2026-12-16,"
  );
  const [selectedSourceId, setSelectedSourceId] = useState("");

  const loadData = useCallback(async () => {
    try {
      setAdminError(null);
      const token = await getAccessToken();
      const s = await apiFetch<OfficialSource[]>("/v1/trade-data/sources", {
        accessToken: token,
      });
      setSources(s);
      if (s.length > 0 && !selectedSourceId) {
        setSelectedSourceId(s[0].id);
      }
      const j = await apiFetch<ImportJob[]>("/v1/internal/data-admin/imports", {
        accessToken: token,
      });
      setJobs(j);
    } catch (err) {
      setAdminError(
        err instanceof Error
          ? err.message
          : "Internal data administration requires internal_admins access."
      );
    }
  }, [selectedSourceId]);

  useEffect(() => {
    void loadData();
  }, [loadData]);

  async function handleMarkSourceCheck(
    sourceId: string,
    availabilityStatus: "UNCHANGED" | "CHANGED_NEEDS_REVIEW"
  ) {
    try {
      setStatusMsg(null);
      const token = await getAccessToken();
      await apiFetch(`/v1/internal/data-admin/sources/${sourceId}/check`, {
        method: "POST",
        accessToken: token,
        body: JSON.stringify({
          availability_status: availabilityStatus,
          check_mode: "MANUAL",
          notes: `Manual review logged via Data Governance console (${availabilityStatus})`,
        }),
      });
      setStatusMsg(`Source check recorded (${availabilityStatus}).`);
      await loadData();
    } catch (err) {
      setAdminError(err instanceof Error ? err.message : "Failed to log check");
    }
  }

  async function handlePreviewImport(e: React.FormEvent) {
    e.preventDefault();
    try {
      setStatusMsg(null);
      setPreviewErrors([]);
      const token = await getAccessToken();
      const res = await apiFetch<{ job: ImportJob; errors: ImportErrorRow[] }>(
        "/v1/internal/data-admin/imports/preview",
        {
          method: "POST",
          accessToken: token,
          body: JSON.stringify({
            dataset_category: "TARIFF",
            source_format: "CSV",
            official_source_id: selectedSourceId || null,
            filename: "manual-upload.csv",
            payload: csvPayload,
          }),
        }
      );
      setPreviewErrors(res.errors);
      setStatusMsg(
        `Previewed ${res.job.total_rows} rows: ${res.job.valid_rows} valid, ${res.job.invalid_rows} invalid.`
      );
      await loadData();
    } catch (err) {
      setAdminError(
        err instanceof Error ? err.message : "Import preview failed"
      );
    }
  }

  async function handleCommitImport(jobId: string) {
    try {
      setStatusMsg(null);
      const token = await getAccessToken();
      await apiFetch(`/v1/internal/data-admin/imports/${jobId}/commit`, {
        method: "POST",
        accessToken: token,
      });
      setStatusMsg("Validated import batch committed.");
      await loadData();
    } catch (err) {
      setAdminError(err instanceof Error ? err.message : "Commit failed");
    }
  }

  return (
    <div className="space-y-6">
      <div>
        <h1 className="text-2xl font-semibold text-slate-900 dark:text-slate-100">
          Official Data Sources & Governance
        </h1>
        <p className="text-sm text-slate-600 dark:text-slate-400">
          Authoritative source registry, source change monitoring, and
          preview-before-commit tariff ingestion.
        </p>
      </div>

      {adminError && (
        <div className="rounded-md border border-amber-200 bg-amber-50 px-4 py-3 text-xs text-amber-900 dark:border-amber-900 dark:bg-amber-950/40 dark:text-amber-300">
          {adminError}
        </div>
      )}

      {statusMsg && (
        <div className="rounded-md border border-emerald-200 bg-emerald-50 px-4 py-3 text-xs text-emerald-800 dark:border-emerald-900 dark:bg-emerald-950/40 dark:text-emerald-300">
          {statusMsg}
        </div>
      )}

      {/* Official Source Registry */}
      <div className="space-y-3 rounded-lg border border-slate-200 bg-white p-5 dark:border-slate-800 dark:bg-slate-900">
        <h2 className="text-sm font-semibold text-slate-900 dark:text-slate-100">
          Central Official Source Registry ({sources.length})
        </h2>
        <div className="overflow-x-auto">
          <table className="w-full text-left text-xs">
            <thead className="border-b border-slate-200 text-slate-500 dark:border-slate-800 dark:text-slate-400">
              <tr>
                <th className="py-2">Source</th>
                <th className="py-2">Authority</th>
                <th className="py-2">Jurisdiction</th>
                <th className="py-2">Status</th>
                <th className="py-2 text-right">Monitor</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-slate-100 dark:divide-slate-800">
              {sources.map((s) => (
                <tr key={s.id}>
                  <td className="py-2 pr-3 font-medium">
                    <a
                      href={s.official_url}
                      target="_blank"
                      rel="noreferrer"
                      className="underline"
                    >
                      {s.source_name}
                    </a>
                  </td>
                  <td className="py-2 pr-3">{s.publishing_authority}</td>
                  <td className="py-2 pr-3">{s.jurisdiction}</td>
                  <td className="py-2 pr-3">
                    <span className="rounded bg-slate-100 px-2 py-0.5 dark:bg-slate-800">
                      {s.verification_status}
                    </span>
                  </td>
                  <td className="space-x-2 py-2 text-right">
                    <button
                      type="button"
                      onClick={() => handleMarkSourceCheck(s.id, "UNCHANGED")}
                      className="rounded border border-slate-300 px-2 py-1 dark:border-slate-700"
                    >
                      Mark Unchanged
                    </button>
                    <button
                      type="button"
                      onClick={() =>
                        handleMarkSourceCheck(s.id, "CHANGED_NEEDS_REVIEW")
                      }
                      className="rounded bg-amber-600 px-2 py-1 text-white"
                    >
                      Flag Changed
                    </button>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </div>

      {/* Controlled CSV Import Preview & Commit */}
      <div className="space-y-3 rounded-lg border border-slate-200 bg-white p-5 dark:border-slate-800 dark:bg-slate-900">
        <h2 className="text-sm font-semibold text-slate-900 dark:text-slate-100">
          Controlled Tariff Dataset Import (Preview Before Commit)
        </h2>
        <form onSubmit={handlePreviewImport} className="space-y-3">
          <div className="flex flex-wrap gap-2">
            <select
              value={selectedSourceId}
              onChange={(e) => setSelectedSourceId(e.target.value)}
              className="rounded border border-slate-300 bg-white px-2.5 py-1.5 text-xs dark:border-slate-700 dark:bg-slate-950"
            >
              {sources.map((s) => (
                <option key={s.id} value={s.id}>
                  {s.source_name}
                </option>
              ))}
            </select>
            <button
              type="submit"
              className="rounded bg-slate-900 px-3 py-1.5 text-xs font-medium text-white dark:bg-slate-100 dark:text-slate-900"
            >
              Validate & Preview CSV
            </button>
          </div>
          <textarea
            rows={4}
            value={csvPayload}
            onChange={(e) => setCsvPayload(e.target.value)}
            className="w-full rounded border border-slate-300 bg-white p-2.5 font-mono text-xs dark:border-slate-700 dark:bg-slate-950"
          />
        </form>

        {previewErrors.length > 0 && (
          <div className="rounded border border-rose-200 bg-rose-50 p-3 text-xs text-rose-900 dark:border-rose-900 dark:bg-rose-950/40 dark:text-rose-300">
            <div className="font-semibold">Validation Errors:</div>
            <ul className="mt-1 list-disc pl-4">
              {previewErrors.map((err) => (
                <li key={err.id}>
                  Row {err.row_number} ({err.error_code}): {err.error_message}
                </li>
              ))}
            </ul>
          </div>
        )}

        {jobs.length > 0 && (
          <ul className="divide-y divide-slate-100 text-xs dark:divide-slate-800">
            {jobs.map((j) => (
              <li
                key={j.id}
                className="flex items-center justify-between py-2"
              >
                <span>
                  <strong>{j.dataset_category}</strong> ({j.source_format}) ·{" "}
                  {j.valid_rows}/{j.total_rows} valid · {j.invalid_rows} invalid
                  · {j.status}
                </span>
                {j.status === "PREVIEWED" && j.invalid_rows === 0 && (
                  <button
                    type="button"
                    onClick={() => handleCommitImport(j.id)}
                    className="rounded bg-emerald-700 px-2.5 py-1 text-white"
                  >
                    Commit Batch
                  </button>
                )}
              </li>
            ))}
          </ul>
        )}
      </div>
    </div>
  );
}
