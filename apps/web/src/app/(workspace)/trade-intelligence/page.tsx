"use client";

import { useState } from "react";
import { apiFetch } from "@/lib/api";
import { createClient } from "@/lib/supabase/client";

interface TariffResult {
  status: string;
  fta_legal_status: string | null;
  eu_cn_code: string | null;
  mfn_rate_pct: number | null;
  fta_rate_pct: number | null;
  staging_category: string | null;
  source_reference: string | null;
  message: string;
}

export default function TradeIntelligencePage() {
  const [cnCode, setCnCode] = useState("61091000");
  const [shipmentDate, setShipmentDate] = useState("2027-02-01");
  const [originVerified, setOriginVerified] = useState(false);
  const [result, setResult] = useState<TariffResult | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [loading, setLoading] = useState(false);

  async function handleCalculate(e: React.FormEvent) {
    e.preventDefault();
    setError(null);
    setResult(null);
    setLoading(true);
    try {
      const supabase = createClient();
      const {
        data: { session },
      } = await supabase.auth.getSession();

      const data = await apiFetch<TariffResult>("/api/v1/tariffs/calculate", {
        method: "POST",
        accessToken: session?.access_token,
        body: JSON.stringify({
          eu_cn_code: cnCode,
          exporting_country: "IN",
          importing_country: "DE",
          shipment_date: shipmentDate,
          origin_verified: originVerified,
        }),
      });
      setResult(data);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Tariff lookup failed");
    } finally {
      setLoading(false);
    }
  }

  return (
    <div className="space-y-6">
      <div>
        <h1 className="text-2xl font-semibold text-slate-900">
          Trade Intelligence
        </h1>
        <p className="text-sm text-slate-600">
          Deterministic MFN vs. India–EU FTA tariff lookup and legal applicability check.
        </p>
      </div>

      <form
        onSubmit={handleCalculate}
        className="grid gap-4 rounded-lg border border-slate-200 bg-white p-5 sm:grid-cols-3"
      >
        <div>
          <label className="block text-xs font-medium text-slate-700">
            EU CN8 / TARIC Code
          </label>
          <input
            type="text"
            value={cnCode}
            onChange={(e) => setCnCode(e.target.value)}
            placeholder="e.g. 61091000"
            className="mt-1 w-full rounded-md border border-slate-300 px-3 py-2 text-sm"
          />
        </div>

        <div>
          <label className="block text-xs font-medium text-slate-700">
            Intended Shipment Date
          </label>
          <input
            type="date"
            value={shipmentDate}
            onChange={(e) => setShipmentDate(e.target.value)}
            className="mt-1 w-full rounded-md border border-slate-300 px-3 py-2 text-sm"
          />
        </div>

        <div className="flex flex-col justify-end gap-2">
          <label className="inline-flex items-center gap-2 text-xs text-slate-700">
            <input
              type="checkbox"
              checked={originVerified}
              onChange={(e) => setOriginVerified(e.target.checked)}
            />
            Origin eligibility verified
          </label>
          <button
            type="submit"
            disabled={loading}
            className="rounded-md bg-slate-900 px-4 py-2 text-sm font-medium text-white hover:bg-slate-800 disabled:opacity-50"
          >
            {loading ? "Calculating..." : "Check Tariff"}
          </button>
        </div>
      </form>

      {error && (
        <div className="rounded-md border border-red-200 bg-red-50 p-4 text-sm text-red-700">
          {error}
        </div>
      )}

      {result && (
        <div className="rounded-lg border border-slate-200 bg-white p-5 text-sm">
          <div className="flex items-center justify-between border-b border-slate-100 pb-3">
            <span className="font-semibold text-slate-900">
              Result: {result.status}
            </span>
            {result.fta_legal_status && (
              <span className="rounded bg-slate-100 px-2 py-0.5 text-xs font-medium text-slate-700">
                FTA Status: {result.fta_legal_status}
              </span>
            )}
          </div>
          <p className="mt-3 text-slate-700">{result.message}</p>
          <dl className="mt-4 grid gap-3 sm:grid-cols-3">
            <div>
              <dt className="text-xs text-slate-500">MFN Rate</dt>
              <dd className="font-medium text-slate-900">
                {result.mfn_rate_pct !== null
                  ? `${result.mfn_rate_pct}%`
                  : "Unavailable"}
              </dd>
            </div>
            <div>
              <dt className="text-xs text-slate-500">FTA Preferential Rate</dt>
              <dd className="font-medium text-slate-900">
                {result.fta_rate_pct !== null
                  ? `${result.fta_rate_pct}%`
                  : "Not Applicable / Unavailable"}
              </dd>
            </div>
            <div>
              <dt className="text-xs text-slate-500">Source</dt>
              <dd className="text-slate-700">
                {result.source_reference ?? "—"}
              </dd>
            </div>
          </dl>
        </div>
      )}
    </div>
  );
}
