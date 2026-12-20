"use client";

import { useState } from "react";
import { useRouter } from "next/navigation";
import { apiFetch } from "@/lib/api";
import { getAccessToken, useActiveOrg } from "@/lib/use-active-org";

interface MaterialDraft {
  material_name: string;
  material_category: string;
  percentage: string;
  origin_country: string;
  supplier_name: string;
}

interface SpecDraft {
  specification_name: string;
  specification_value: string;
  unit: string;
}

export default function NewProductPage() {
  const router = useRouter();
  const { activeOrgId } = useActiveOrg();

  const [name, setName] = useState("");
  const [sku, setSku] = useState("");
  const [description, setDescription] = useState("");
  const [category, setCategory] = useState("");
  const [brand, setBrand] = useState("");
  const [modelNumber, setModelNumber] = useState("");
  const [mfgCountry, setMfgCountry] = useState("");
  const [claimedOrigin, setClaimedOrigin] = useState("");

  const [materials, setMaterials] = useState<MaterialDraft[]>([]);
  const [specs, setSpecs] = useState<SpecDraft[]>([]);
  const [error, setError] = useState<string | null>(null);
  const [submitting, setSubmitting] = useState(false);

  async function submitProduct(status: "DRAFT" | "ACTIVE") {
    if (!activeOrgId) {
      setError("Select or create an organisation first.");
      return;
    }
    if (!name.trim()) {
      setError("Product name is required.");
      return;
    }
    setError(null);
    setSubmitting(true);
    try {
      const token = await getAccessToken();
      const res = await apiFetch<{ product: { id: string } }>(
        `/v1/organisations/${activeOrgId}/products`,
        {
          method: "POST",
          accessToken: token,
          body: JSON.stringify({
            name,
            sku: sku || null,
            description: description || null,
            product_category: category || null,
            product_status: status,
            brand_name: brand || null,
            model_number: modelNumber || null,
            country_of_manufacture: mfgCountry || null,
            country_of_origin_claimed: claimedOrigin || null,
            materials: materials
              .filter((m) => m.material_name.trim())
              .map((m) => ({
                material_name: m.material_name,
                material_category: m.material_category || null,
                percentage: m.percentage ? Number(m.percentage) : null,
                origin_country: m.origin_country || null,
                supplier_name: m.supplier_name || null,
              })),
            specifications: specs
              .filter((s) => s.specification_name.trim() && s.specification_value.trim())
              .map((s) => ({
                specification_name: s.specification_name,
                specification_value: s.specification_value,
                unit: s.unit || null,
              })),
          }),
        }
      );
      router.push(`/products/${res.product.id}`);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to save product");
    } finally {
      setSubmitting(false);
    }
  }

  return (
    <div className="mx-auto max-w-3xl space-y-6">
      <div>
        <h1 className="text-2xl font-semibold text-slate-900">New Product</h1>
        <p className="text-sm text-slate-600">
          Save incomplete products as drafts at any time, or save as active.
        </p>
      </div>

      {error && (
        <p className="rounded-md bg-red-50 px-4 py-2 text-xs text-red-700">
          {error}
        </p>
      )}

      <div className="grid gap-4 rounded-lg border border-slate-200 bg-white p-5 sm:grid-cols-2">
        <h2 className="sm:col-span-2 text-sm font-semibold text-slate-900">
          Basic Information
        </h2>
        <div>
          <label className="block text-xs font-medium text-slate-700">
            Product Name *
          </label>
          <input
            type="text"
            value={name}
            onChange={(e) => setName(e.target.value)}
            className="mt-1 w-full rounded-md border border-slate-300 px-3 py-2 text-sm"
          />
        </div>
        <div>
          <label className="block text-xs font-medium text-slate-700">
            Internal SKU
          </label>
          <input
            type="text"
            value={sku}
            onChange={(e) => setSku(e.target.value)}
            className="mt-1 w-full rounded-md border border-slate-300 px-3 py-2 text-sm"
          />
        </div>
        <div>
          <label className="block text-xs font-medium text-slate-700">
            Category
          </label>
          <input
            type="text"
            value={category}
            onChange={(e) => setCategory(e.target.value)}
            placeholder="e.g. Knitted Apparel"
            className="mt-1 w-full rounded-md border border-slate-300 px-3 py-2 text-sm"
          />
        </div>
        <div>
          <label className="block text-xs font-medium text-slate-700">
            Brand / Model Number
          </label>
          <div className="mt-1 grid grid-cols-2 gap-2">
            <input
              type="text"
              placeholder="Brand"
              value={brand}
              onChange={(e) => setBrand(e.target.value)}
              className="rounded-md border border-slate-300 px-3 py-2 text-sm"
            />
            <input
              type="text"
              placeholder="Model #"
              value={modelNumber}
              onChange={(e) => setModelNumber(e.target.value)}
              className="rounded-md border border-slate-300 px-3 py-2 text-sm"
            />
          </div>
        </div>
        <div className="sm:col-span-2">
          <label className="block text-xs font-medium text-slate-700">
            Description
          </label>
          <textarea
            rows={2}
            value={description}
            onChange={(e) => setDescription(e.target.value)}
            className="mt-1 w-full rounded-md border border-slate-300 px-3 py-2 text-sm"
          />
        </div>
      </div>

      <div className="grid gap-4 rounded-lg border border-slate-200 bg-white p-5 sm:grid-cols-2">
        <h2 className="sm:col-span-2 text-sm font-semibold text-slate-900">
          Trade Information
        </h2>
        <div>
          <label className="block text-xs font-medium text-slate-700">
            Country of Manufacture (ISO 2-letter)
          </label>
          <input
            type="text"
            maxLength={2}
            value={mfgCountry}
            onChange={(e) => setMfgCountry(e.target.value.toUpperCase())}
            placeholder="e.g. IN"
            className="mt-1 w-full rounded-md border border-slate-300 px-3 py-2 text-sm"
          />
        </div>
        <div>
          <label className="block text-xs font-medium text-slate-700">
            Claimed Country of Origin (ISO 2-letter)
          </label>
          <input
            type="text"
            maxLength={2}
            value={claimedOrigin}
            onChange={(e) => setClaimedOrigin(e.target.value.toUpperCase())}
            placeholder="e.g. IN"
            className="mt-1 w-full rounded-md border border-slate-300 px-3 py-2 text-sm"
          />
        </div>
      </div>

      <div className="space-y-3 rounded-lg border border-slate-200 bg-white p-5">
        <div className="flex items-center justify-between">
          <h2 className="text-sm font-semibold text-slate-900">Materials</h2>
          <button
            type="button"
            onClick={() =>
              setMaterials((m) => [
                ...m,
                {
                  material_name: "",
                  material_category: "",
                  percentage: "",
                  origin_country: "",
                  supplier_name: "",
                },
              ])
            }
            className="rounded border border-slate-300 px-2.5 py-1 text-xs font-medium"
          >
            + Add Material
          </button>
        </div>
        {materials.map((m, idx) => (
          <div key={idx} className="grid gap-2 sm:grid-cols-5">
            <input
              placeholder="Material *"
              value={m.material_name}
              onChange={(e) => {
                const next = [...materials];
                next[idx].material_name = e.target.value;
                setMaterials(next);
              }}
              className="rounded border border-slate-300 px-2.5 py-1.5 text-xs"
            />
            <input
              placeholder="Category"
              value={m.material_category}
              onChange={(e) => {
                const next = [...materials];
                next[idx].material_category = e.target.value;
                setMaterials(next);
              }}
              className="rounded border border-slate-300 px-2.5 py-1.5 text-xs"
            />
            <input
              type="number"
              placeholder="%"
              value={m.percentage}
              onChange={(e) => {
                const next = [...materials];
                next[idx].percentage = e.target.value;
                setMaterials(next);
              }}
              className="rounded border border-slate-300 px-2.5 py-1.5 text-xs"
            />
            <input
              maxLength={2}
              placeholder="Origin (IN)"
              value={m.origin_country}
              onChange={(e) => {
                const next = [...materials];
                next[idx].origin_country = e.target.value.toUpperCase();
                setMaterials(next);
              }}
              className="rounded border border-slate-300 px-2.5 py-1.5 text-xs"
            />
            <input
              placeholder="Supplier"
              value={m.supplier_name}
              onChange={(e) => {
                const next = [...materials];
                next[idx].supplier_name = e.target.value;
                setMaterials(next);
              }}
              className="rounded border border-slate-300 px-2.5 py-1.5 text-xs"
            />
          </div>
        ))}
      </div>

      <div className="space-y-3 rounded-lg border border-slate-200 bg-white p-5">
        <div className="flex items-center justify-between">
          <h2 className="text-sm font-semibold text-slate-900">
            Specifications
          </h2>
          <button
            type="button"
            onClick={() =>
              setSpecs((s) => [
                ...s,
                { specification_name: "", specification_value: "", unit: "" },
              ])
            }
            className="rounded border border-slate-300 px-2.5 py-1 text-xs font-medium"
          >
            + Add Specification
          </button>
        </div>
        {specs.map((s, idx) => (
          <div key={idx} className="grid gap-2 sm:grid-cols-3">
            <input
              placeholder="Name (e.g. GSM)"
              value={s.specification_name}
              onChange={(e) => {
                const next = [...specs];
                next[idx].specification_name = e.target.value;
                setSpecs(next);
              }}
              className="rounded border border-slate-300 px-2.5 py-1.5 text-xs"
            />
            <input
              placeholder="Value (e.g. 180)"
              value={s.specification_value}
              onChange={(e) => {
                const next = [...specs];
                next[idx].specification_value = e.target.value;
                setSpecs(next);
              }}
              className="rounded border border-slate-300 px-2.5 py-1.5 text-xs"
            />
            <input
              placeholder="Unit (e.g. g/m2)"
              value={s.unit}
              onChange={(e) => {
                const next = [...specs];
                next[idx].unit = e.target.value;
                setSpecs(next);
              }}
              className="rounded border border-slate-300 px-2.5 py-1.5 text-xs"
            />
          </div>
        ))}
      </div>

      <div className="flex gap-3">
        <button
          type="button"
          disabled={submitting}
          onClick={() => submitProduct("DRAFT")}
          className="rounded-md border border-slate-300 bg-white px-4 py-2 text-sm font-medium text-slate-700 hover:bg-slate-100 disabled:opacity-50"
        >
          Save as Draft
        </button>
        <button
          type="button"
          disabled={submitting}
          onClick={() => submitProduct("ACTIVE")}
          className="rounded-md bg-slate-900 px-4 py-2 text-sm font-medium text-white hover:bg-slate-800 disabled:opacity-50"
        >
          Save Active Product
        </button>
      </div>
    </div>
  );
}
