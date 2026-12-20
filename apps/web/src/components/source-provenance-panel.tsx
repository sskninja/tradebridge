"use client";

import { useEffect, useState } from "react";
import { apiFetch } from "@/lib/api";
import { getAccessToken } from "@/lib/use-active-org";

interface OfficialSource {
  id: string;
  source_name: string;
  publishing_authority: string;
  source_category: string;
  official_url: string;
  jurisdiction: string;
  publication_date: string | null;
  effective_from: string | null;
  last_verified_at: string | null;
  verification_status: string;
}

interface DatasetVersion {
  id: string;
  dataset_category: string;
  version_tag: string;
  effective_from: string;
  status: string;
}

export function SourceProvenancePanel({
  category,
  title = "Official Source & Data Confidence",
}: {
  category: "TARIFF" | "ORIGIN_RULE" | "COMPLIANCE";
  title?: string;
}) {
  const [sources, setSources] = useState<OfficialSource[]>([]);
  const [versions, setVersions] = useState<DatasetVersion[]>([]);
  const [expanded, setExpanded] = useState(false);

  useEffect(() => {
    let mounted = true;
    (async () => {
      try {
        const token = await getAccessToken();
        const [s, v] = await Promise.all([
          apiFetch<OfficialSource[]>("/v1/trade-data/sources", {
            accessToken: token,
          }).catch(() => []),
          apiFetch<DatasetVersion[]>("/v1/trade-data/dataset-versions", {
            accessToken: token,
          }).catch(() => []),
        ]);
        if (!mounted) return;
        setSources(s);
        setVersions(v.filter((item) => item.dataset_category === category));
      } catch {
        // Non-blocking provenance display
      }
    })();
    return () => {
      mounted = false;
    };
  }, [category]);

  const unverifiedCount = sources.filter(
    (s) => s.verification_status !== "VERIFIED"
  ).length;

  return (
    <div className="rounded-lg border border-slate-200 bg-white p-4 text-xs dark:border-slate-800 dark:bg-slate-900">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <div className="space-y-0.5">
          <div className="font-semibold text-slate-900 dark:text-slate-100">
            {title}
          </div>
          <p className="text-slate-600 dark:text-slate-400">
            {versions.length > 0
              ? `Dataset: ${versions[0].version_tag} (effective ${versions[0].effective_from})`
              : "No published dataset version yet — unverified or missing items require review."}
            {unverifiedCount > 0 &&
              ` · ${unverifiedCount} source(s) pending verification`}
          </p>
        </div>
        <button
          type="button"
          onClick={() => setExpanded((prev) => !prev)}
          className="rounded border border-slate-300 px-2.5 py-1 font-medium text-slate-700 hover:bg-slate-50 dark:border-slate-700 dark:text-slate-200 dark:hover:bg-slate-800"
        >
          {expanded ? "Hide Sources" : `Inspect Sources (${sources.length})`}
        </button>
      </div>

      {expanded && (
        <ul className="mt-3 divide-y divide-slate-100 border-t border-slate-100 pt-2 dark:divide-slate-800 dark:border-slate-800">
          {sources.map((s) => (
            <li
              key={s.id}
              className="flex flex-wrap items-center justify-between gap-2 py-2"
            >
              <div>
                <a
                  href={s.official_url}
                  target="_blank"
                  rel="noreferrer"
                  className="font-medium text-slate-900 underline dark:text-slate-100"
                >
                  {s.source_name}
                </a>
                <div className="text-[11px] text-slate-500 dark:text-slate-400">
                  {s.publishing_authority} · {s.jurisdiction} · Published:{" "}
                  {s.publication_date ?? "—"} · Verified:{" "}
                  {s.last_verified_at
                    ? s.last_verified_at.slice(0, 10)
                    : "Pending"}
                </div>
              </div>
              <span className="rounded bg-slate-100 px-2 py-0.5 font-medium text-slate-700 dark:bg-slate-800 dark:text-slate-300">
                {s.verification_status}
              </span>
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}
