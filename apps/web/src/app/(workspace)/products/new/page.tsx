"use client";

import { useState } from "react";
import { useRouter } from "next/navigation";
import { ImagePlus, Plus, Trash2, X } from "lucide-react";
import { apiFetch } from "@/lib/api";
import { createClient } from "@/lib/supabase/client";
import { getAccessToken, useActiveOrg } from "@/lib/use-active-org";
import { PageHeader } from "@/components/patterns/page-header";
import { Alert } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Input } from "@/components/ui/input";
import { Textarea } from "@/components/ui/textarea";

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

interface MediaDraft {
  file: File;
  previewUrl: string;
  isVideo: boolean;
}

export default function NewProductPage() {
  const router = useRouter();
  const { activeOrgId } = useActiveOrg();

  const [name, setName] = useState("");
  const [sku, setSku] = useState("");
  const [description, setDescription] = useState("");
  const [category, setCategory] = useState("");
  const [productType, setProductType] = useState("");
  const [brand, setBrand] = useState("");
  const [modelNumber, setModelNumber] = useState("");
  const [mfgCountry, setMfgCountry] = useState("");
  const [claimedOrigin, setClaimedOrigin] = useState("");
  const [unitOfMeasure, setUnitOfMeasure] = useState("");
  const [targetCost, setTargetCost] = useState("");
  const [targetCurrency, setTargetCurrency] = useState("INR");

  const [mediaItems, setMediaItems] = useState<MediaDraft[]>([]);
  const [dragActive, setDragActive] = useState(false);

  const [materials, setMaterials] = useState<MaterialDraft[]>([]);
  const [specs, setSpecs] = useState<SpecDraft[]>([]);
  const [error, setError] = useState<string | null>(null);
  const [submitting, setSubmitting] = useState(false);

  function addMediaFiles(fileList: FileList | null) {
    if (!fileList || fileList.length === 0) return;
    setError(null);
    const next: MediaDraft[] = [];
    for (const file of Array.from(fileList)) {
      const isImage = file.type.startsWith("image/");
      const isVideo = file.type.startsWith("video/");
      if (!isImage && !isVideo) {
        setError(`Unsupported file type "${file.name}". Drop any image or video file.`);
        continue;
      }
      next.push({
        file,
        previewUrl: URL.createObjectURL(file),
        isVideo,
      });
    }
    if (next.length > 0) {
      setMediaItems((prev) => [...prev, ...next]);
    }
  }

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
            specifications: [
              ...(productType.trim()
                ? [
                    {
                      specification_name: "Product Type",
                      specification_value: productType.trim(),
                      unit: null,
                    },
                  ]
                : []),
              ...(unitOfMeasure.trim()
                ? [
                    {
                      specification_name: "Unit of Measure",
                      specification_value: unitOfMeasure.trim(),
                      unit: null,
                    },
                  ]
                : []),
              ...(targetCost.trim()
                ? [
                    {
                      specification_name: "Target Cost",
                      specification_value: targetCost.trim(),
                      unit: targetCurrency.trim() || "INR",
                    },
                  ]
                : []),
              ...specs
                .filter(
                  (s) =>
                    s.specification_name.trim() && s.specification_value.trim()
                )
                .map((s) => ({
                  specification_name: s.specification_name,
                  specification_value: s.specification_value,
                  unit: s.unit || null,
                })),
            ],
          }),
        }
      );

      for (const item of mediaItems) {
        const file = item.file;
        const storagePath = `${activeOrgId}/products/${res.product.id}/${Date.now()}-${file.name}`;
        const supabase = createClient();
        const { error: uploadErr } = await supabase.storage
          .from("trade-documents")
          .upload(storagePath, file, { upsert: false });

        if (uploadErr) {
          throw new Error(`Media upload failed (${file.name}): ${uploadErr.message}`);
        }
        await apiFetch(`/v1/organisations/${activeOrgId}/documents`, {
          method: "POST",
          accessToken: token,
          body: JSON.stringify({
            filename: file.name,
            display_name: `${name.trim()} — ${item.isVideo ? "Product Video" : "Product Image"}`,
            document_type: "PRODUCT_SPECIFICATION",
            product_id: res.product.id,
            storage_path: storagePath,
            mime_type: file.type || (item.isVideo ? "video/mp4" : "image/png"),
            size_bytes: file.size,
          }),
        });
      }

      router.push(`/products/${res.product.id}`);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to save product");
    } finally {
      setSubmitting(false);
    }
  }

  return (
    <div className="mx-auto max-w-3xl space-y-6">
      <PageHeader
        title="New Product"
        description="Save incomplete products as drafts at any time, or save as active."
      />

      {error && <Alert variant="destructive">{error}</Alert>}

      <Card>
        <CardHeader>
          <CardTitle>Basic Information</CardTitle>
        </CardHeader>
        <CardContent className="grid gap-4 sm:grid-cols-2">
          <div>
            <label className="block text-xs font-medium text-[var(--muted-foreground)]">
              Product Name *
            </label>
            <Input
              type="text"
              value={name}
              onChange={(e) => setName(e.target.value)}
              className="mt-1"
            />
          </div>
          <div>
            <label className="block text-xs font-medium text-[var(--muted-foreground)]">
              Internal SKU
            </label>
            <Input
              type="text"
              value={sku}
              onChange={(e) => setSku(e.target.value)}
              className="mt-1"
            />
          </div>
          <div>
            <label className="block text-xs font-medium text-[var(--muted-foreground)]">
              Category
            </label>
            <Input
              type="text"
              value={category}
              onChange={(e) => setCategory(e.target.value)}
              placeholder="e.g. Apparel"
              className="mt-1"
            />
          </div>
          <div>
            <label className="block text-xs font-medium text-[var(--muted-foreground)]">
              Product Type
            </label>
            <Input
              type="text"
              value={productType}
              onChange={(e) => setProductType(e.target.value)}
              placeholder="e.g. T-Shirt"
              className="mt-1"
            />
          </div>
          <div>
            <label className="block text-xs font-medium text-[var(--muted-foreground)]">
              Brand / Model Number
            </label>
            <div className="mt-1 grid grid-cols-2 gap-2">
              <Input
                type="text"
                placeholder="Brand"
                value={brand}
                onChange={(e) => setBrand(e.target.value)}
              />
              <Input
                type="text"
                placeholder="Model #"
                value={modelNumber}
                onChange={(e) => setModelNumber(e.target.value)}
              />
            </div>
          </div>
          <div className="sm:col-span-2">
            <label className="block text-xs font-medium text-[var(--muted-foreground)]">
              Description
            </label>
            <Textarea
              rows={2}
              value={description}
              onChange={(e) => setDescription(e.target.value)}
              className="mt-1"
            />
          </div>
        </CardContent>
      </Card>

      <Card>
        <CardHeader>
          <CardTitle>Product Media — Images &amp; Videos (Optional)</CardTitle>
        </CardHeader>
        <CardContent className="space-y-3">
          <label
            onDragOver={(e) => {
              e.preventDefault();
              setDragActive(true);
            }}
            onDragLeave={() => setDragActive(false)}
            onDrop={(e) => {
              e.preventDefault();
              setDragActive(false);
              addMediaFiles(e.dataTransfer.files);
            }}
            className={`flex cursor-pointer flex-col items-center justify-center rounded-lg border-2 border-dashed px-4 py-6 text-center transition-colors ${
              dragActive
                ? "border-[var(--accent)] bg-[var(--muted)]"
                : "border-[var(--border)] bg-[var(--card)] hover:bg-[var(--muted)]/50"
            }`}
          >
            <ImagePlus className="h-6 w-6 text-[var(--muted-foreground)]" />
            <span className="mt-2 text-xs font-medium">
              Drag &amp; drop product images or videos here, or click to browse
            </span>
            <span className="mt-1 text-[11px] text-[var(--muted-foreground)]">
              Supports all image &amp; video formats (PNG, JPG, WEBP, GIF, AVIF, HEIC, MP4, MOV, WEBM, MKV, AVI, etc.)
            </span>
            <input
              type="file"
              multiple
              accept="image/*,video/*"
              className="hidden"
              onChange={(e) => {
                addMediaFiles(e.target.files);
                e.target.value = "";
              }}
            />
          </label>

          {mediaItems.length > 0 && (
            <div className="grid gap-3 sm:grid-cols-3">
              {mediaItems.map((item, idx) => (
                <div
                  key={`${item.file.name}-${idx}`}
                  className="relative overflow-hidden rounded-md border border-[var(--border)] bg-[var(--background)] p-2"
                >
                  {item.isVideo ? (
                    <video
                      src={item.previewUrl}
                      controls
                      className="h-32 w-full rounded object-cover"
                    />
                  ) : (
                    /* eslint-disable-next-line @next/next/no-img-element */
                    <img
                      src={item.previewUrl}
                      alt={item.file.name}
                      className="h-32 w-full rounded object-cover"
                    />
                  )}
                  <div className="mt-1.5 flex items-center justify-between gap-2">
                    <span className="truncate text-[11px] text-[var(--muted-foreground)]">
                      {item.file.name}
                    </span>
                    <button
                      type="button"
                      aria-label="Remove media"
                      onClick={() =>
                        setMediaItems((prev) => prev.filter((_, i) => i !== idx))
                      }
                      className="shrink-0 rounded p-0.5 text-rose-600 hover:bg-[var(--muted)]"
                    >
                      <X className="h-3.5 w-3.5" />
                    </button>
                  </div>
                </div>
              ))}
            </div>
          )}
        </CardContent>
      </Card>

      <Card>
        <CardHeader>
          <CardTitle>Trade Information</CardTitle>
        </CardHeader>
        <CardContent className="grid gap-4 sm:grid-cols-2">
          <div>
            <label className="block text-xs font-medium text-[var(--muted-foreground)]">
              Country of Manufacture (ISO 2-letter)
            </label>
            <Input
              type="text"
              maxLength={2}
              value={mfgCountry}
              onChange={(e) => setMfgCountry(e.target.value.toUpperCase())}
              placeholder="e.g. IN"
              className="mt-1"
            />
          </div>
          <div>
            <label className="block text-xs font-medium text-[var(--muted-foreground)]">
              Claimed Country of Origin (ISO 2-letter)
            </label>
            <Input
              type="text"
              maxLength={2}
              value={claimedOrigin}
              onChange={(e) => setClaimedOrigin(e.target.value.toUpperCase())}
              placeholder="e.g. IN"
              className="mt-1"
            />
          </div>
          <div>
            <label className="block text-xs font-medium text-[var(--muted-foreground)]">
              Unit of Measure
            </label>
            <Input
              type="text"
              value={unitOfMeasure}
              onChange={(e) => setUnitOfMeasure(e.target.value)}
              placeholder="e.g. Piece"
              className="mt-1"
            />
          </div>
          <div>
            <label className="block text-xs font-medium text-[var(--muted-foreground)]">
              Target Cost &amp; Currency
            </label>
            <div className="mt-1 grid grid-cols-3 gap-2">
              <Input
                type="number"
                step="0.01"
                value={targetCost}
                onChange={(e) => setTargetCost(e.target.value)}
                placeholder="e.g. 400"
                className="col-span-2"
              />
              <Input
                type="text"
                maxLength={3}
                value={targetCurrency}
                onChange={(e) => setTargetCurrency(e.target.value.toUpperCase())}
                placeholder="INR"
              />
            </div>
          </div>
        </CardContent>
      </Card>

      <Card>
        <CardHeader className="flex flex-row items-center justify-between space-y-0">
          <CardTitle>Materials</CardTitle>
          <Button
            type="button"
            variant="outline"
            size="sm"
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
          >
            <Plus className="h-3.5 w-3.5" />
            Add Material
          </Button>
        </CardHeader>
        <CardContent className="space-y-2.5">
          {materials.length === 0 && (
            <p className="text-xs text-[var(--muted-foreground)]">
              No materials added yet. Click &ldquo;Add Material&rdquo; to
              specify fibre composition.
            </p>
          )}
          {materials.map((m, idx) => (
            <div key={idx} className="grid gap-2 sm:grid-cols-6">
              <Input
                placeholder="Material *"
                value={m.material_name}
                onChange={(e) => {
                  const next = [...materials];
                  next[idx].material_name = e.target.value;
                  setMaterials(next);
                }}
              />
              <Input
                placeholder="Category"
                value={m.material_category}
                onChange={(e) => {
                  const next = [...materials];
                  next[idx].material_category = e.target.value;
                  setMaterials(next);
                }}
              />
              <Input
                type="number"
                placeholder="%"
                value={m.percentage}
                onChange={(e) => {
                  const next = [...materials];
                  next[idx].percentage = e.target.value;
                  setMaterials(next);
                }}
              />
              <Input
                maxLength={2}
                placeholder="Origin (IN)"
                value={m.origin_country}
                onChange={(e) => {
                  const next = [...materials];
                  next[idx].origin_country = e.target.value.toUpperCase();
                  setMaterials(next);
                }}
              />
              <Input
                placeholder="Supplier"
                value={m.supplier_name}
                onChange={(e) => {
                  const next = [...materials];
                  next[idx].supplier_name = e.target.value;
                  setMaterials(next);
                }}
              />
              <Button
                type="button"
                variant="ghost"
                size="sm"
                aria-label="Remove material"
                onClick={() =>
                  setMaterials((prev) => prev.filter((_, i) => i !== idx))
                }
                className="text-rose-600 hover:text-rose-700"
              >
                <Trash2 className="h-4 w-4" />
                Remove
              </Button>
            </div>
          ))}
        </CardContent>
      </Card>

      <Card>
        <CardHeader className="flex flex-row items-center justify-between space-y-0">
          <CardTitle>Specifications</CardTitle>
          <Button
            type="button"
            variant="outline"
            size="sm"
            onClick={() =>
              setSpecs((s) => [
                ...s,
                { specification_name: "", specification_value: "", unit: "" },
              ])
            }
          >
            <Plus className="h-3.5 w-3.5" />
            Add Specification
          </Button>
        </CardHeader>
        <CardContent className="space-y-2.5">
          {specs.length === 0 && (
            <p className="text-xs text-[var(--muted-foreground)]">
              No specifications added yet. Click &ldquo;Add Specification&rdquo;
              to add GSM, dimensions, or weave details.
            </p>
          )}
          {specs.map((s, idx) => (
            <div key={idx} className="grid gap-2 sm:grid-cols-4">
              <Input
                placeholder="Name (e.g. GSM)"
                value={s.specification_name}
                onChange={(e) => {
                  const next = [...specs];
                  next[idx].specification_name = e.target.value;
                  setSpecs(next);
                }}
              />
              <Input
                placeholder="Value (e.g. 180)"
                value={s.specification_value}
                onChange={(e) => {
                  const next = [...specs];
                  next[idx].specification_value = e.target.value;
                  setSpecs(next);
                }}
              />
              <Input
                placeholder="Unit (e.g. g/m2)"
                value={s.unit}
                onChange={(e) => {
                  const next = [...specs];
                  next[idx].unit = e.target.value;
                  setSpecs(next);
                }}
              />
              <Button
                type="button"
                variant="ghost"
                size="sm"
                aria-label="Remove specification"
                onClick={() =>
                  setSpecs((prev) => prev.filter((_, i) => i !== idx))
                }
                className="text-rose-600 hover:text-rose-700"
              >
                <Trash2 className="h-4 w-4" />
                Remove
              </Button>
            </div>
          ))}
        </CardContent>
      </Card>

      <div className="flex gap-3">
        <Button
          type="button"
          variant="outline"
          disabled={submitting}
          onClick={() => submitProduct("DRAFT")}
        >
          Save as Draft
        </Button>
        <Button
          type="button"
          disabled={submitting}
          onClick={() => submitProduct("ACTIVE")}
        >
          Save Active Product
        </Button>
      </div>
    </div>
  );
}
