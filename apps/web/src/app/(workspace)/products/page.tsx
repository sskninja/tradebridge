"use client";

import { useCallback, useEffect, useState } from "react";
import Link from "next/link";
import { Plus } from "lucide-react";
import { apiFetch } from "@/lib/api";
import { getAccessToken, useActiveOrg } from "@/lib/use-active-org";

interface Product {
  id: string;
  sku: string | null;
  name: string;
  product_category: string | null;
  product_status: string;
  country_of_manufacture: string | null;
  updated_at: string;
}

export default function ProductsPage() {
  const { activeOrgId } = useActiveOrg();
  const [items, setItems] = useState<Product[]>([]);
  const [search, setSearch] = useState("");
  const [status, setStatus] = useState("");
  const [category, setCategory] = useState("");
  const [offset, setOffset] = useState(0);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const limit = 20;

  const loadProducts = useCallback(async () => {
    if (!activeOrgId) return;
    setLoading(true);
    setError(null);
    try {
      const token = await getAccessToken();
      const params = new URLSearchParams({
        limit: String(limit),
        offset: String(offset),
      });
      if (search.trim()) params.set("search", search.trim());
      if (status) params.set("status", status);
      if (category.trim()) params.set("category", category.trim());

      const res = await apiFetch<{ items: Product[] }>(
        `/v1/organisations/${activeOrgId}/products?${params.toString()}`,
        { accessToken: token }
      );
      setItems(res.items);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to load products");
    } finally {
      setLoading(false);
    }
  }, [activeOrgId, search, status, category, offset]);

  useEffect(() => {
    void loadProducts();
  }, [loadProducts]);

  return (
    <div className="space-y-6">
      <div className="flex flex-wrap items-center justify-between gap-4">
        <div>
          <h1 className="text-2xl font-semibold text-slate-900">Products</h1>
          <p className="text-sm text-slate-600">
            Organisation product catalogue, material composition, specifications, and classifications.
          </p>
        </div>
        <Link
          href="/products/new"
          className="inline-flex items-center gap-1.5 rounded-md bg-slate-900 px-3.5 py-2 text-sm font-medium text-white hover:bg-slate-800"
        >
          <Plus className="h-4 w-4" />
          New Product
        </Link>
      </div>

      <div className="grid gap-3 rounded-lg border border-slate-200 bg-white p-4 sm:grid-cols-3">
        <input
          type="text"
          value={search}
          onChange={(e) => {
            setOffset(0);
            setSearch(e.target.value);
          }}
          placeholder="Search by product name or SKU..."
          className="rounded-md border border-slate-300 px-3 py-2 text-sm"
        />
        <select
          value={status}
          onChange={(e) => {
            setOffset(0);
            setStatus(e.target.value);
          }}
          className="rounded-md border border-slate-300 px-3 py-2 text-sm"
        >
          <option value="">All Statuses</option>
          <option value="ACTIVE">ACTIVE</option>
          <option value="DRAFT">DRAFT</option>
          <option value="ARCHIVED">ARCHIVED</option>
        </select>
        <input
          type="text"
          value={category}
          onChange={(e) => {
            setOffset(0);
            setCategory(e.target.value);
          }}
          placeholder="Filter by category..."
          className="rounded-md border border-slate-300 px-3 py-2 text-sm"
        />
      </div>

      {error && (
        <p className="rounded-md bg-red-50 px-4 py-2 text-xs text-red-700">
          {error}
        </p>
      )}

      <div className="rounded-lg border border-slate-200 bg-white p-5">
        {!activeOrgId ? (
          <p className="text-sm text-slate-500">
            Select or create an organisation in{" "}
            <Link href="/onboarding" className="underline">
              Onboarding
            </Link>{" "}
            to manage products.
          </p>
        ) : loading ? (
          <p className="text-sm text-slate-500">Loading products...</p>
        ) : items.length === 0 ? (
          <p className="text-sm text-slate-500">
            No products found. Create your first product to get started.
          </p>
        ) : (
          <table className="w-full text-left text-sm">
            <thead className="border-b border-slate-200 text-xs text-slate-500">
              <tr>
                <th className="py-2">Product Name</th>
                <th className="py-2">SKU</th>
                <th className="py-2">Category</th>
                <th className="py-2">Manufacture</th>
                <th className="py-2">Status</th>
                <th className="py-2">Updated</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-slate-100">
              {items.map((p) => (
                <tr key={p.id}>
                  <td className="py-2.5 font-medium text-slate-900">
                    <Link
                      href={`/products/${p.id}`}
                      className="hover:underline"
                    >
                      {p.name}
                    </Link>
                  </td>
                  <td className="py-2.5 text-slate-600">{p.sku ?? "—"}</td>
                  <td className="py-2.5 text-slate-600">
                    {p.product_category ?? "—"}
                  </td>
                  <td className="py-2.5 text-slate-600">
                    {p.country_of_manufacture ?? "—"}
                  </td>
                  <td className="py-2.5">
                    <span className="rounded bg-slate-100 px-2 py-0.5 text-xs font-medium text-slate-700">
                      {p.product_status}
                    </span>
                  </td>
                  <td className="py-2.5 text-xs text-slate-500">
                    {new Date(p.updated_at).toLocaleDateString()}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        )}

        <div className="mt-4 flex items-center justify-between border-t border-slate-100 pt-3 text-xs">
          <button
            type="button"
            disabled={offset === 0}
            onClick={() => setOffset((o) => Math.max(0, o - limit))}
            className="rounded border border-slate-300 px-3 py-1 disabled:opacity-40"
          >
            Previous
          </button>
          <span className="text-slate-500">
            Showing {items.length} item(s)
          </span>
          <button
            type="button"
            disabled={items.length < limit}
            onClick={() => setOffset((o) => o + limit)}
            className="rounded border border-slate-300 px-3 py-1 disabled:opacity-40"
          >
            Next
          </button>
        </div>
      </div>
    </div>
  );
}
