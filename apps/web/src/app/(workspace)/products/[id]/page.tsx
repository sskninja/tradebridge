"use client";

import { useCallback, useEffect, useState } from "react";
import Link from "next/link";
import { useParams } from "next/navigation";
import { apiFetch } from "@/lib/api";
import { getAccessToken, useActiveOrg } from "@/lib/use-active-org";

interface ProductDetail {
  product: {
    id: string;
    sku: string | null;
    name: string;
    description: string;
    product_category: string | null;
    product_status: string;
    country_of_manufacture: string | null;
    country_of_origin_claimed: string | null;
  };
  materials: Array<{
    id: string;
    material_name: string;
    percentage: number | null;
    origin_country: string | null;
  }>;
  specifications: Array<{
    id: string;
    specification_name: string;
    specification_value: string;
    unit: string | null;
  }>;
  classifications: Array<{
    id: string;
    jurisdiction: string;
    classification_system: string;
    classification_code: string | null;
    classification_description: string | null;
    classification_status: string;
  }>;
  audit_events: Array<{
    id: string;
    action: string;
    created_at: string;
  }>;
  composition_total_pct: number;
  composition_is_complete_100: boolean;
  completeness: {
    score_pct: number;
    complete_items: string[];
    missing_items: string[];
  };
}

export default function ProductDetailPage() {
  const params = useParams<{ id: string }>();
  const { activeOrgId } = useActiveOrg();
  const [detail, setDetail] = useState<ProductDetail | null>(null);
  const [error, setError] = useState<string | null>(null);

  const [matName, setMatName] = useState("");
  const [matPct, setMatPct] = useState("");
  const [specName, setSpecName] = useState("");
  const [specVal, setSpecVal] = useState("");
  const [specUnit, setSpecUnit] = useState("");
  const [clsSystem, setClsSystem] = useState("EU_CN");
  const [clsJurisdiction, setClsJurisdiction] = useState("EU");
  const [clsCode, setClsCode] = useState("");

  const loadDetail = useCallback(async () => {
    if (!activeOrgId || !params.id) return;
    try {
      const token = await getAccessToken();
      const data = await apiFetch<ProductDetail>(
        `/v1/organisations/${activeOrgId}/products/${params.id}`,
        { accessToken: token }
      );
      setDetail(data);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to load product");
    }
  }, [activeOrgId, params.id]);

  useEffect(() => {
    void loadDetail();
  }, [loadDetail]);

  async function handleArchiveRestore() {
    if (!activeOrgId || !detail) return;
    const action =
      detail.product.product_status === "ARCHIVED" ? "restore" : "archive";
    const token = await getAccessToken();
    await apiFetch(
      `/v1/organisations/${activeOrgId}/products/${detail.product.id}/${action}`,
      { method: "POST", accessToken: token }
    );
    await loadDetail();
  }

  async function handleAddMaterial(e: React.FormEvent) {
    e.preventDefault();
    if (!activeOrgId || !detail) return;
    const token = await getAccessToken();
    await apiFetch(
      `/v1/organisations/${activeOrgId}/products/${detail.product.id}/materials`,
      {
        method: "POST",
        accessToken: token,
        body: JSON.stringify({
          material_name: matName,
          percentage: matPct ? Number(matPct) : null,
        }),
      }
    );
    setMatName("");
    setMatPct("");
    await loadDetail();
  }

  async function handleAddSpec(e: React.FormEvent) {
    e.preventDefault();
    if (!activeOrgId || !detail) return;
    const token = await getAccessToken();
    await apiFetch(
      `/v1/organisations/${activeOrgId}/products/${detail.product.id}/specifications`,
      {
        method: "POST",
        accessToken: token,
        body: JSON.stringify({
          specification_name: specName,
          specification_value: specVal,
          unit: specUnit || null,
        }),
      }
    );
    setSpecName("");
    setSpecVal("");
    setSpecUnit("");
    await loadDetail();
  }

  async function handleAddClassification(e: React.FormEvent) {
    e.preventDefault();
    if (!activeOrgId || !detail) return;
    const token = await getAccessToken();
    await apiFetch(
      `/v1/organisations/${activeOrgId}/products/${detail.product.id}/classifications`,
      {
        method: "POST",
        accessToken: token,
        body: JSON.stringify({
          jurisdiction: clsJurisdiction,
          classification_system: clsSystem,
          classification_code: clsCode,
        }),
      }
    );
    setClsCode("");
    await loadDetail();
  }

  if (error) {
    return (
      <p className="rounded-md bg-red-50 px-4 py-2 text-xs text-red-700">
        {error}
      </p>
    );
  }
  if (!detail) {
    return <p className="text-sm text-slate-500">Loading product...</p>;
  }

  const { product, completeness } = detail;

  return (
    <div className="space-y-6">
      <div className="flex flex-wrap items-center justify-between gap-4">
        <div>
          <h1 className="text-2xl font-semibold text-slate-900">
            {product.name}
          </h1>
          <p className="text-sm text-slate-600">
            SKU: {product.sku ?? "—"} · Status: {product.product_status} ·
            Manufacture: {product.country_of_manufacture ?? "—"}
          </p>
        </div>
        <div className="flex gap-2">
          <Link
            href={`/products/${product.id}/origin`}
            className="rounded-md bg-slate-900 px-3 py-1.5 text-xs font-medium text-white hover:bg-slate-800"
          >
            Origin & FTA Eligibility
          </Link>
          <Link
            href={`/products/${product.id}/compliance`}
            className="rounded-md border border-slate-300 px-3 py-1.5 text-xs font-medium hover:bg-slate-100"
          >
            Compliance & Testing
          </Link>
          <button
            type="button"
            onClick={handleArchiveRestore}
            className="rounded-md border border-slate-300 px-3 py-1.5 text-xs font-medium"
          >
            {product.product_status === "ARCHIVED" ? "Restore Product" : "Archive Product"}
          </button>
        </div>
      </div>

      {/* Completeness Indicator */}
      <div className="rounded-lg border border-slate-200 bg-white p-5">
        <div className="flex items-center justify-between">
          <h2 className="text-sm font-semibold text-slate-900">
            Data Completeness ({completeness.score_pct}%)
          </h2>
          <span className="text-xs text-slate-500">
            Data completeness indicator — not customs/legal approval
          </span>
        </div>
        {completeness.missing_items.length > 0 && (
          <p className="mt-2 text-xs text-amber-700">
            Missing: {completeness.missing_items.join(", ")}
          </p>
        )}
      </div>

      {/* Materials */}
      <div className="space-y-3 rounded-lg border border-slate-200 bg-white p-5">
        <div className="flex items-center justify-between">
          <h2 className="text-sm font-semibold text-slate-900">
            Materials & Composition (Total: {detail.composition_total_pct}%)
          </h2>
          {!detail.composition_is_complete_100 && detail.materials.length > 0 && (
            <span className="text-xs text-amber-700">
              Composition total does not equal 100%
            </span>
          )}
        </div>
        <ul className="divide-y divide-slate-100 text-sm">
          {detail.materials.map((m) => (
            <li key={m.id} className="flex justify-between py-1.5">
              <span>{m.material_name}</span>
              <span className="text-slate-600">
                {m.percentage !== null ? `${m.percentage}%` : "—"}
              </span>
            </li>
          ))}
        </ul>
        <form onSubmit={handleAddMaterial} className="flex gap-2 pt-2">
          <input
            required
            placeholder="Material"
            value={matName}
            onChange={(e) => setMatName(e.target.value)}
            className="flex-1 rounded border border-slate-300 px-2.5 py-1.5 text-xs"
          />
          <input
            type="number"
            placeholder="%"
            value={matPct}
            onChange={(e) => setMatPct(e.target.value)}
            className="w-24 rounded border border-slate-300 px-2.5 py-1.5 text-xs"
          />
          <button
            type="submit"
            className="rounded bg-slate-900 px-3 py-1.5 text-xs font-medium text-white"
          >
            Add
          </button>
        </form>
      </div>

      {/* Specifications */}
      <div className="space-y-3 rounded-lg border border-slate-200 bg-white p-5">
        <h2 className="text-sm font-semibold text-slate-900">Specifications</h2>
        <ul className="divide-y divide-slate-100 text-sm">
          {detail.specifications.map((s) => (
            <li key={s.id} className="flex justify-between py-1.5">
              <span>{s.specification_name}</span>
              <span className="text-slate-600">
                {s.specification_value} {s.unit ?? ""}
              </span>
            </li>
          ))}
        </ul>
        <form onSubmit={handleAddSpec} className="flex gap-2 pt-2">
          <input
            required
            placeholder="Spec name"
            value={specName}
            onChange={(e) => setSpecName(e.target.value)}
            className="flex-1 rounded border border-slate-300 px-2.5 py-1.5 text-xs"
          />
          <input
            required
            placeholder="Value"
            value={specVal}
            onChange={(e) => setSpecVal(e.target.value)}
            className="flex-1 rounded border border-slate-300 px-2.5 py-1.5 text-xs"
          />
          <input
            placeholder="Unit"
            value={specUnit}
            onChange={(e) => setSpecUnit(e.target.value)}
            className="w-24 rounded border border-slate-300 px-2.5 py-1.5 text-xs"
          />
          <button
            type="submit"
            className="rounded bg-slate-900 px-3 py-1.5 text-xs font-medium text-white"
          >
            Add
          </button>
        </form>
      </div>

      {/* Classifications */}
      <div className="space-y-3 rounded-lg border border-slate-200 bg-white p-5">
        <h2 className="text-sm font-semibold text-slate-900">Classifications</h2>
        <ul className="divide-y divide-slate-100 text-sm">
          {detail.classifications.map((c) => (
            <li key={c.id} className="flex items-center justify-between py-1.5">
              <span>
                {c.jurisdiction} · {c.classification_system}:{" "}
                <strong>{c.classification_code}</strong>
              </span>
              <span className="rounded bg-slate-100 px-2 py-0.5 text-xs">
                {c.classification_status}
              </span>
            </li>
          ))}
        </ul>
        <form onSubmit={handleAddClassification} className="flex flex-wrap gap-2 pt-2">
          <input
            required
            placeholder="Jurisdiction (EU/IN)"
            value={clsJurisdiction}
            onChange={(e) => setClsJurisdiction(e.target.value.toUpperCase())}
            className="w-28 rounded border border-slate-300 px-2.5 py-1.5 text-xs"
          />
          <select
            value={clsSystem}
            onChange={(e) => setClsSystem(e.target.value)}
            className="rounded border border-slate-300 px-2.5 py-1.5 text-xs"
          >
            <option value="HS">HS</option>
            <option value="ITC_HS">ITC_HS</option>
            <option value="EU_CN">EU_CN</option>
            <option value="EU_TARIC">EU_TARIC</option>
          </select>
          <input
            required
            placeholder="Code"
            value={clsCode}
            onChange={(e) => setClsCode(e.target.value)}
            className="flex-1 rounded border border-slate-300 px-2.5 py-1.5 text-xs"
          />
          <button
            type="submit"
            className="rounded bg-slate-900 px-3 py-1.5 text-xs font-medium text-white"
          >
            Add Code
          </button>
        </form>
      </div>

      {/* Documents & Activity */}
      <div className="grid gap-4 sm:grid-cols-2">
        <div className="rounded-lg border border-slate-200 bg-white p-5">
          <h2 className="text-sm font-semibold text-slate-900">Documents</h2>
          <p className="mt-2 text-xs text-slate-500">
            No product documents attached yet.
          </p>
        </div>
        <div className="rounded-lg border border-slate-200 bg-white p-5">
          <h2 className="text-sm font-semibold text-slate-900">
            Activity History
          </h2>
          <ul className="mt-2 space-y-1 text-xs text-slate-600">
            {detail.audit_events.map((ev) => (
              <li key={ev.id}>
                {ev.action} · {new Date(ev.created_at).toLocaleString()}
              </li>
            ))}
          </ul>
        </div>
      </div>
    </div>
  );
}
