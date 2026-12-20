"use client";

import { useCallback, useEffect, useState } from "react";
import { apiFetch } from "@/lib/api";
import { getAccessToken, useActiveOrg } from "@/lib/use-active-org";

interface ComplianceItem {
  code: string;
  title: string;
  applicability: string;
  rationale: string;
  source: string;
}

interface SupplierDeclaration {
  id: string;
  supplier_name: string | null;
  supplier_country: string | null;
  declaration_type: string;
  verification_status: string;
  created_at: string;
}

export default function SuppliersPage() {
  const { activeOrgId } = useActiveOrg();
  const [declarations, setDeclarations] = useState<SupplierDeclaration[]>([]);
  const [supplierName, setSupplierName] = useState("");
  const [supplierCountry, setSupplierCountry] = useState("IN");
  const [declError, setDeclError] = useState<string | null>(null);

  const [destination, setDestination] = useState("DE");
  const [fibrePct, setFibrePct] = useState("100");
  const [animalOrigin, setAnimalOrigin] = useState(false);
  const [metalTrims, setMetalTrims] = useState(false);
  const [items, setItems] = useState<ComplianceItem[]>([]);
  const [error, setError] = useState<string | null>(null);
  const [loading, setLoading] = useState(false);

  const loadDeclarations = useCallback(async () => {
    if (!activeOrgId) return;
    try {
      const token = await getAccessToken();
      const rows = await apiFetch<SupplierDeclaration[]>(
        `/v1/organisations/${activeOrgId}/supplier-declarations`,
        { accessToken: token }
      );
      setDeclarations(rows);
    } catch {
      // ignore if unauthenticated
    }
  }, [activeOrgId]);

  useEffect(() => {
    void loadDeclarations();
  }, [loadDeclarations]);

  async function handleAddDeclaration(e: React.FormEvent) {
    e.preventDefault();
    if (!activeOrgId) {
      setDeclError("Select or create an organisation first.");
      return;
    }
    setDeclError(null);
    try {
      const token = await getAccessToken();
      await apiFetch(`/v1/organisations/${activeOrgId}/supplier-declarations`, {
        method: "POST",
        accessToken: token,
        body: JSON.stringify({
          supplier_name: supplierName,
          supplier_country: supplierCountry,
        }),
      });
      setSupplierName("");
      await loadDeclarations();
    } catch (err) {
      setDeclError(err instanceof Error ? err.message : "Failed to save declaration");
    }
  }

  async function handleComplianceCheck(e: React.FormEvent) {
    e.preventDefault();
    setError(null);
    setLoading(true);
    try {
      const token = await getAccessToken();
      const res = await apiFetch<ComplianceItem[]>("/api/v1/compliance/check", {
        method: "POST",
        accessToken: token,
        body: JSON.stringify({
          destination_country: destination,
          textile_fibre_pct: Number(fibrePct),
          has_animal_origin_parts: animalOrigin,
          has_metal_trims: metalTrims,
        }),
      });
      setItems(res);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Compliance check failed");
    } finally {
      setLoading(false);
    }
  }

  return (
    <div className="space-y-6">
      <div>
        <h1 className="text-2xl font-semibold text-slate-900">
          Suppliers & EU Compliance
        </h1>
        <p className="text-sm text-slate-600">
          Record supplier origin declarations and check EU textile compliance applicability (Reg 1007/2011, REACH, GPSR).
        </p>
      </div>

      <div className="space-y-4 rounded-lg border border-slate-200 bg-white p-5">
        <h2 className="text-sm font-semibold text-slate-900">
          Supplier Declarations
        </h2>
        <form onSubmit={handleAddDeclaration} className="flex flex-wrap gap-2">
          <input
            required
            placeholder="Supplier name"
            value={supplierName}
            onChange={(e) => setSupplierName(e.target.value)}
            className="flex-1 rounded border border-slate-300 px-3 py-1.5 text-sm"
          />
          <input
            maxLength={2}
            required
            placeholder="Country"
            value={supplierCountry}
            onChange={(e) => setSupplierCountry(e.target.value.toUpperCase())}
            className="w-24 rounded border border-slate-300 px-3 py-1.5 text-sm"
          />
          <button
            type="submit"
            className="rounded-md bg-slate-900 px-4 py-1.5 text-sm font-medium text-white"
          >
            Record Declaration
          </button>
        </form>
        {declError && (
          <p className="text-xs text-red-600">{declError}</p>
        )}
        {declarations.length > 0 && (
          <ul className="divide-y divide-slate-100 text-xs">
            {declarations.map((d) => (
              <li key={d.id} className="flex justify-between py-2">
                <span>
                  <strong>{d.supplier_name}</strong> ({d.supplier_country}) ·{" "}
                  {d.declaration_type}
                </span>
                <span className="rounded bg-slate-100 px-2 py-0.5">
                  {d.verification_status}
                </span>
              </li>
            ))}
          </ul>
        )}
      </div>

      <form
        onSubmit={handleComplianceCheck}
        className="grid gap-4 rounded-lg border border-slate-200 bg-white p-5 sm:grid-cols-4"
      >
        <div>
          <label className="block text-xs font-medium text-slate-700">
            Destination EU Country
          </label>
          <input
            type="text"
            maxLength={2}
            value={destination}
            onChange={(e) => setDestination(e.target.value.toUpperCase())}
            className="mt-1 w-full rounded-md border border-slate-300 px-3 py-2 text-sm"
          />
        </div>
        <div>
          <label className="block text-xs font-medium text-slate-700">
            Textile Fibre % by Weight
          </label>
          <input
            type="number"
            min="0"
            max="100"
            value={fibrePct}
            onChange={(e) => setFibrePct(e.target.value)}
            className="mt-1 w-full rounded-md border border-slate-300 px-3 py-2 text-sm"
          />
        </div>
        <div className="flex flex-col justify-center gap-2 text-xs text-slate-700">
          <label className="inline-flex items-center gap-2">
            <input
              type="checkbox"
              checked={animalOrigin}
              onChange={(e) => setAnimalOrigin(e.target.checked)}
            />
            Contains animal-origin parts
          </label>
          <label className="inline-flex items-center gap-2">
            <input
              type="checkbox"
              checked={metalTrims}
              onChange={(e) => setMetalTrims(e.target.checked)}
            />
            Has metal trims (buttons/zips)
          </label>
        </div>
        <div className="flex items-end">
          <button
            type="submit"
            disabled={loading}
            className="w-full rounded-md bg-slate-900 px-4 py-2 text-sm font-medium text-white hover:bg-slate-800 disabled:opacity-50"
          >
            {loading ? "Checking..." : "Check EU Compliance"}
          </button>
        </div>
        {error && (
          <p className="sm:col-span-4 rounded-md bg-red-50 px-3 py-2 text-xs text-red-700">
            {error}
          </p>
        )}
      </form>

      {items.length > 0 && (
        <div className="space-y-3">
          {items.map((item) => (
            <div
              key={item.code}
              className="rounded-lg border border-slate-200 bg-white p-4"
            >
              <div className="flex items-center justify-between">
                <h3 className="text-sm font-semibold text-slate-900">
                  {item.title}
                </h3>
                <span className="rounded bg-slate-100 px-2 py-0.5 text-xs font-medium text-slate-700">
                  {item.applicability}
                </span>
              </div>
              <p className="mt-1.5 text-xs text-slate-600">{item.rationale}</p>
              <p className="mt-1 text-xs text-slate-500">
                Source: {item.source}
              </p>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
