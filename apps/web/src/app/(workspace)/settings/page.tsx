"use client";

import { useState } from "react";
import { apiFetch } from "@/lib/api";
import { getAccessToken, useActiveOrg, type Organisation } from "@/lib/use-active-org";

export default function SettingsPage() {
  const { orgs, loading, error, reload } = useActiveOrg();
  const [name, setName] = useState("");
  const [orgType, setOrgType] = useState<"EXPORTER" | "IMPORTER" | "BOTH">("EXPORTER");
  const [countryCode, setCountryCode] = useState("IN");
  const [iecCode, setIecCode] = useState("");
  const [eoriNumber, setEoriNumber] = useState("");
  const [submitting, setSubmitting] = useState(false);
  const [formError, setFormError] = useState<string | null>(null);

  async function handleCreateOrg(e: React.FormEvent) {
    e.preventDefault();
    setFormError(null);
    setSubmitting(true);
    try {
      const token = await getAccessToken();
      await apiFetch<Organisation>("/api/v1/organisations", {
        method: "POST",
        accessToken: token,
        body: JSON.stringify({
          name,
          org_type: orgType,
          country_code: countryCode,
          iec_code: iecCode || null,
          eori_number: eoriNumber || null,
        }),
      });
      setName("");
      setIecCode("");
      setEoriNumber("");
      await reload();
    } catch (err) {
      setFormError(err instanceof Error ? err.message : "Failed to create organisation");
    } finally {
      setSubmitting(false);
    }
  }

  return (
    <div className="space-y-6">
      <div>
        <h1 className="text-2xl font-semibold text-slate-900">Settings</h1>
        <p className="text-sm text-slate-600">
          Create and manage your organisations (IEC / EORI) and team access.
        </p>
      </div>

      <form
        onSubmit={handleCreateOrg}
        className="grid gap-4 rounded-lg border border-slate-200 bg-white p-5 sm:grid-cols-2"
      >
        <div className="sm:col-span-2">
          <h2 className="text-sm font-semibold text-slate-900">
            Create Organisation
          </h2>
        </div>

        <div>
          <label className="block text-xs font-medium text-slate-700">
            Organisation Name
          </label>
          <input
            type="text"
            required
            value={name}
            onChange={(e) => setName(e.target.value)}
            placeholder="e.g. Tiruppur Cottons Pvt Ltd"
            className="mt-1 w-full rounded-md border border-slate-300 px-3 py-2 text-sm"
          />
        </div>

        <div>
          <label className="block text-xs font-medium text-slate-700">
            Type
          </label>
          <select
            value={orgType}
            onChange={(e) =>
              setOrgType(e.target.value as "EXPORTER" | "IMPORTER" | "BOTH")
            }
            className="mt-1 w-full rounded-md border border-slate-300 px-3 py-2 text-sm"
          >
            <option value="EXPORTER">Exporter</option>
            <option value="IMPORTER">Importer</option>
            <option value="BOTH">Both</option>
          </select>
        </div>

        <div>
          <label className="block text-xs font-medium text-slate-700">
            Country (ISO 2-letter)
          </label>
          <input
            type="text"
            maxLength={2}
            required
            value={countryCode}
            onChange={(e) => setCountryCode(e.target.value.toUpperCase())}
            className="mt-1 w-full rounded-md border border-slate-300 px-3 py-2 text-sm"
          />
        </div>

        <div>
          <label className="block text-xs font-medium text-slate-700">
            IEC Code (India) / EORI (EU)
          </label>
          <div className="mt-1 grid grid-cols-2 gap-2">
            <input
              type="text"
              value={iecCode}
              onChange={(e) => setIecCode(e.target.value)}
              placeholder="IEC"
              className="rounded-md border border-slate-300 px-3 py-2 text-sm"
            />
            <input
              type="text"
              value={eoriNumber}
              onChange={(e) => setEoriNumber(e.target.value)}
              placeholder="EORI"
              className="rounded-md border border-slate-300 px-3 py-2 text-sm"
            />
          </div>
        </div>

        {formError && (
          <p className="sm:col-span-2 rounded-md bg-red-50 px-3 py-2 text-xs text-red-700">
            {formError}
          </p>
        )}

        <div className="sm:col-span-2">
          <button
            type="submit"
            disabled={submitting}
            className="rounded-md bg-slate-900 px-4 py-2 text-sm font-medium text-white hover:bg-slate-800 disabled:opacity-50"
          >
            {submitting ? "Creating..." : "Create Organisation"}
          </button>
        </div>
      </form>

      <div className="rounded-lg border border-slate-200 bg-white p-5">
        <h2 className="text-sm font-semibold text-slate-900">
          Your Organisations
        </h2>
        {loading ? (
          <p className="mt-3 text-sm text-slate-500">Loading...</p>
        ) : error ? (
          <p className="mt-3 text-sm text-red-600">{error}</p>
        ) : orgs.length === 0 ? (
          <p className="mt-3 text-sm text-slate-500">
            No organisations yet. Sign in and create one above.
          </p>
        ) : (
          <ul className="mt-3 divide-y divide-slate-100 text-sm">
            {orgs.map((o) => (
              <li key={o.id} className="flex items-center justify-between py-2.5">
                <div>
                  <p className="font-medium text-slate-900">{o.name}</p>
                  <p className="text-xs text-slate-500">
                    {o.org_type} · {o.country_code}
                    {o.iec_code ? ` · IEC: ${o.iec_code}` : ""}
                    {o.eori_number ? ` · EORI: ${o.eori_number}` : ""}
                  </p>
                </div>
              </li>
            ))}
          </ul>
        )}
      </div>
    </div>
  );
}
