"use client";

import { useCallback, useEffect, useState } from "react";
import { apiFetch } from "@/lib/api";
import { getAccessToken, useActiveOrg } from "@/lib/use-active-org";

interface Product {
  id: string;
  sku: string | null;
  name: string;
  intended_use: string;
  country_of_origin: string;
}

export default function ProductsPage() {
  const { orgs, activeOrgId, setActiveOrgId } = useActiveOrg();
  const [products, setProducts] = useState<Product[]>([]);
  const [name, setName] = useState("");
  const [sku, setSku] = useState("");
  const [intendedUse, setIntendedUse] = useState("Apparel");
  const [materialName, setMaterialName] = useState("Cotton");
  const [materialPct, setMaterialPct] = useState("100");
  const [error, setError] = useState<string | null>(null);
  const [submitting, setSubmitting] = useState(false);

  const loadProducts = useCallback(async () => {
    if (!activeOrgId) return;
    try {
      const token = await getAccessToken();
      const rows = await apiFetch<Product[]>(
        `/api/v1/organisations/${activeOrgId}/products`,
        { accessToken: token }
      );
      setProducts(rows);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to load products");
    }
  }, [activeOrgId]);

  useEffect(() => {
    void loadProducts();
  }, [loadProducts]);

  async function handleCreateProduct(e: React.FormEvent) {
    e.preventDefault();
    if (!activeOrgId) {
      setError("Create or select an organisation in Settings first.");
      return;
    }
    setError(null);
    setSubmitting(true);
    try {
      const token = await getAccessToken();
      await apiFetch(`/api/v1/organisations/${activeOrgId}/products`, {
        method: "POST",
        accessToken: token,
        body: JSON.stringify({
          sku: sku || null,
          name,
          intended_use: intendedUse,
          country_of_origin: "IN",
          materials: [
            {
              material_name: materialName,
              percentage: Number(materialPct),
              origin_country: "IN",
            },
          ],
        }),
      });
      setName("");
      setSku("");
      await loadProducts();
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to create product");
    } finally {
      setSubmitting(false);
    }
  }

  return (
    <div className="space-y-6">
      <div className="flex flex-wrap items-center justify-between gap-4">
        <div>
          <h1 className="text-2xl font-semibold text-slate-900">Products</h1>
          <p className="text-sm text-slate-600">
            Manage textile, apparel, and home-furnishing SKUs, composition, and HS/CN classifications.
          </p>
        </div>
        {orgs.length > 0 && (
          <select
            value={activeOrgId}
            onChange={(e) => setActiveOrgId(e.target.value)}
            className="rounded-md border border-slate-300 bg-white px-3 py-1.5 text-sm"
          >
            {orgs.map((o) => (
              <option key={o.id} value={o.id}>
                {o.name}
              </option>
            ))}
          </select>
        )}
      </div>

      <form
        onSubmit={handleCreateProduct}
        className="grid gap-4 rounded-lg border border-slate-200 bg-white p-5 sm:grid-cols-3"
      >
        <div>
          <label className="block text-xs font-medium text-slate-700">
            Product Name
          </label>
          <input
            type="text"
            required
            value={name}
            onChange={(e) => setName(e.target.value)}
            placeholder="e.g. Men's Combed Cotton T-Shirt"
            className="mt-1 w-full rounded-md border border-slate-300 px-3 py-2 text-sm"
          />
        </div>
        <div>
          <label className="block text-xs font-medium text-slate-700">
            SKU
          </label>
          <input
            type="text"
            value={sku}
            onChange={(e) => setSku(e.target.value)}
            placeholder="e.g. TB-TEE-001"
            className="mt-1 w-full rounded-md border border-slate-300 px-3 py-2 text-sm"
          />
        </div>
        <div>
          <label className="block text-xs font-medium text-slate-700">
            Intended Use
          </label>
          <input
            type="text"
            value={intendedUse}
            onChange={(e) => setIntendedUse(e.target.value)}
            className="mt-1 w-full rounded-md border border-slate-300 px-3 py-2 text-sm"
          />
        </div>
        <div>
          <label className="block text-xs font-medium text-slate-700">
            Primary Fibre
          </label>
          <input
            type="text"
            required
            value={materialName}
            onChange={(e) => setMaterialName(e.target.value)}
            className="mt-1 w-full rounded-md border border-slate-300 px-3 py-2 text-sm"
          />
        </div>
        <div>
          <label className="block text-xs font-medium text-slate-700">
            Fibre %
          </label>
          <input
            type="number"
            min="1"
            max="100"
            required
            value={materialPct}
            onChange={(e) => setMaterialPct(e.target.value)}
            className="mt-1 w-full rounded-md border border-slate-300 px-3 py-2 text-sm"
          />
        </div>
        <div className="flex items-end">
          <button
            type="submit"
            disabled={submitting}
            className="w-full rounded-md bg-slate-900 px-4 py-2 text-sm font-medium text-white hover:bg-slate-800 disabled:opacity-50"
          >
            {submitting ? "Adding..." : "Add Product"}
          </button>
        </div>
        {error && (
          <p className="sm:col-span-3 rounded-md bg-red-50 px-3 py-2 text-xs text-red-700">
            {error}
          </p>
        )}
      </form>

      <div className="rounded-lg border border-slate-200 bg-white p-5">
        <h2 className="text-sm font-semibold text-slate-900">Product Catalogue</h2>
        {products.length === 0 ? (
          <p className="mt-3 text-sm text-slate-500">
            No products recorded yet.
          </p>
        ) : (
          <table className="mt-3 w-full text-left text-sm">
            <thead className="border-b border-slate-200 text-xs text-slate-500">
              <tr>
                <th className="py-2">Name</th>
                <th className="py-2">SKU</th>
                <th className="py-2">Use</th>
                <th className="py-2">Origin</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-slate-100">
              {products.map((p) => (
                <tr key={p.id}>
                  <td className="py-2 font-medium text-slate-900">{p.name}</td>
                  <td className="py-2 text-slate-600">{p.sku ?? "—"}</td>
                  <td className="py-2 text-slate-600">{p.intended_use}</td>
                  <td className="py-2 text-slate-600">{p.country_of_origin}</td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </div>
    </div>
  );
}
