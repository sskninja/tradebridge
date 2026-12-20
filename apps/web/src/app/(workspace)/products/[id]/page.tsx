"use client";

import { useCallback, useEffect, useState } from "react";
import Link from "next/link";
import { useParams } from "next/navigation";
import { ImagePlus, Pencil, Trash2, X } from "lucide-react";
import { apiFetch } from "@/lib/api";
import { createClient } from "@/lib/supabase/client";
import { getAccessToken, useActiveOrg } from "@/lib/use-active-org";
import { PageHeader } from "@/components/patterns/page-header";
import { StatusBadge } from "@/components/patterns/status-badge";
import { LoadingState } from "@/components/patterns/loading-state";
import { Alert } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Input } from "@/components/ui/input";
import { Select } from "@/components/ui/select";
import { TabsList, TabsTrigger } from "@/components/ui/tabs";
import { Textarea } from "@/components/ui/textarea";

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
    brand_name: string | null;
    model_number: string | null;
  };
  materials: Array<{
    id: string;
    material_name: string;
    material_category: string | null;
    percentage: number | null;
    origin_country: string | null;
    supplier_name: string | null;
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

interface ProductMediaDoc {
  id: string;
  filename: string;
  display_name: string | null;
  mime_type: string;
  product_id: string | null;
  signed_url?: string;
}

export default function ProductDetailPage() {
  const params = useParams<{ id: string }>();
  const { activeOrgId } = useActiveOrg();
  const [detail, setDetail] = useState<ProductDetail | null>(null);
  const [mediaDocs, setMediaDocs] = useState<ProductMediaDoc[]>([]);
  const [activeTab, setActiveTab] = useState<
    "overview" | "materials" | "classifications" | "trade" | "activity"
  >("overview");
  const [error, setError] = useState<string | null>(null);
  const [statusMsg, setStatusMsg] = useState<string | null>(null);

  // Edit Basic Info state
  const [editing, setEditing] = useState(false);
  const [editName, setEditName] = useState("");
  const [editSku, setEditSku] = useState("");
  const [editCategory, setEditCategory] = useState("");
  const [editDescription, setEditDescription] = useState("");
  const [editMfgCountry, setEditMfgCountry] = useState("");
  const [editClaimedOrigin, setEditClaimedOrigin] = useState("");
  const [editBrand, setEditBrand] = useState("");
  const [editModel, setEditModel] = useState("");
  const [editStatus, setEditStatus] = useState("ACTIVE");

  // Add Material / Spec / Classification / Media
  const [matName, setMatName] = useState("");
  const [matPct, setMatPct] = useState("");
  const [matOrigin, setMatOrigin] = useState("");
  const [specName, setSpecName] = useState("");
  const [specVal, setSpecVal] = useState("");
  const [specUnit, setSpecUnit] = useState("");
  const [clsSystem, setClsSystem] = useState("EU_CN");
  const [clsJurisdiction, setClsJurisdiction] = useState("EU");
  const [clsCode, setClsCode] = useState("");
  const [uploadingMedia, setUploadingMedia] = useState(false);
  const [dragActive, setDragActive] = useState(false);

  const loadDetail = useCallback(async () => {
    if (!activeOrgId || !params.id) return;
    try {
      setError(null);
      const token = await getAccessToken();
      const [data, allDocs] = await Promise.all([
        apiFetch<ProductDetail>(
          `/v1/organisations/${activeOrgId}/products/${params.id}`,
          { accessToken: token }
        ),
        apiFetch<ProductMediaDoc[]>(
          `/v1/organisations/${activeOrgId}/documents`,
          { accessToken: token }
        ).catch(() => []),
      ]);
      setDetail(data);
      setEditName(data.product.name);
      setEditSku(data.product.sku ?? "");
      setEditCategory(data.product.product_category ?? "");
      setEditDescription(data.product.description ?? "");
      setEditMfgCountry(data.product.country_of_manufacture ?? "");
      setEditClaimedOrigin(data.product.country_of_origin_claimed ?? "");
      setEditBrand(data.product.brand_name ?? "");
      setEditModel(data.product.model_number ?? "");
      setEditStatus(data.product.product_status);

      const linked = allDocs.filter((d) => d.product_id === params.id);
      const withUrls = await Promise.all(
        linked.map(async (d) => {
          if (
            d.mime_type.startsWith("image/") ||
            d.mime_type.startsWith("video/")
          ) {
            try {
              const dl = await apiFetch<{
                storage_bucket: string;
                storage_path: string;
                signed_url_ttl_seconds: number;
              }>(`/v1/organisations/${activeOrgId}/documents/${d.id}/download`, {
                accessToken: token,
              });
              const supabase = createClient();
              const { data: signed } = await supabase.storage
                .from(dl.storage_bucket)
                .createSignedUrl(dl.storage_path, dl.signed_url_ttl_seconds);
              return { ...d, signed_url: signed?.signedUrl };
            } catch {
              return d;
            }
          }
          return d;
        })
      );
      setMediaDocs(withUrls);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to load product");
    }
  }, [activeOrgId, params.id]);

  useEffect(() => {
    void loadDetail();
  }, [loadDetail]);

  async function handleSaveBasicInfo(e: React.FormEvent) {
    e.preventDefault();
    if (!activeOrgId || !detail) return;
    setError(null);
    setStatusMsg(null);
    try {
      const token = await getAccessToken();
      await apiFetch(
        `/v1/organisations/${activeOrgId}/products/${detail.product.id}`,
        {
          method: "PATCH",
          accessToken: token,
          body: JSON.stringify({
            name: editName,
            sku: editSku || null,
            product_category: editCategory || null,
            description: editDescription,
            country_of_manufacture: editMfgCountry || null,
            country_of_origin_claimed: editClaimedOrigin || null,
            brand_name: editBrand || null,
            model_number: editModel || null,
            product_status: editStatus,
          }),
        }
      );
      setEditing(false);
      setStatusMsg("Product details updated.");
      await loadDetail();
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to update product");
    }
  }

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

  async function handleMediaUpload(fileList: FileList | null) {
    if (!fileList || fileList.length === 0 || !activeOrgId || !detail) return;
    setError(null);
    setUploadingMedia(true);
    try {
      const token = await getAccessToken();
      const supabase = createClient();
      for (const file of Array.from(fileList)) {
        const isImage = file.type.startsWith("image/");
        const isVideo = file.type.startsWith("video/");
        if (!isImage && !isVideo) {
          setError(`Unsupported file "${file.name}". Please upload images or videos.`);
          continue;
        }
        const storagePath = `${activeOrgId}/products/${detail.product.id}/${Date.now()}-${file.name}`;
        const { error: upErr } = await supabase.storage
          .from("trade-documents")
          .upload(storagePath, file, { upsert: false });
        if (upErr) throw new Error(upErr.message);

        await apiFetch(`/v1/organisations/${activeOrgId}/documents`, {
          method: "POST",
          accessToken: token,
          body: JSON.stringify({
            filename: file.name,
            display_name: `${detail.product.name} — ${isVideo ? "Product Video" : "Product Image"}`,
            document_type: "PRODUCT_SPECIFICATION",
            product_id: detail.product.id,
            storage_path: storagePath,
            mime_type: file.type || (isVideo ? "video/mp4" : "image/png"),
            size_bytes: file.size,
          }),
        });
      }
      setStatusMsg("Product media uploaded.");
      await loadDetail();
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to upload media");
    } finally {
      setUploadingMedia(false);
    }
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
          origin_country: matOrigin || null,
        }),
      }
    );
    setMatName("");
    setMatPct("");
    setMatOrigin("");
    await loadDetail();
  }

  async function handleDeleteMaterial(materialId: string) {
    if (!activeOrgId || !detail) return;
    const token = await getAccessToken();
    await apiFetch(
      `/v1/organisations/${activeOrgId}/products/${detail.product.id}/materials/${materialId}`,
      { method: "DELETE", accessToken: token }
    );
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

  async function handleDeleteSpec(specId: string) {
    if (!activeOrgId || !detail) return;
    const token = await getAccessToken();
    await apiFetch(
      `/v1/organisations/${activeOrgId}/products/${detail.product.id}/specifications/${specId}`,
      { method: "DELETE", accessToken: token }
    );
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
          classification_status: "USER_ENTERED",
        }),
      }
    );
    setClsCode("");
    await loadDetail();
  }

  async function handleDeleteClassification(clsId: string) {
    if (!activeOrgId || !detail) return;
    const token = await getAccessToken();
    await apiFetch(
      `/v1/organisations/${activeOrgId}/products/${detail.product.id}/classifications/${clsId}`,
      { method: "DELETE", accessToken: token }
    );
    await loadDetail();
  }

  if (!detail) {
    return error ? <Alert variant="destructive">{error}</Alert> : <LoadingState rows={5} />;
  }

  const p = detail.product;

  return (
    <div className="space-y-6">
      <PageHeader
        title={p.name}
        description={`SKU: ${p.sku ?? "—"} · Category: ${p.product_category ?? "—"} · Origin: ${p.country_of_origin_claimed ?? p.country_of_manufacture ?? "—"}`}
        actions={
          <Button variant="outline" size="sm" onClick={handleArchiveRestore}>
            {p.product_status === "ARCHIVED"
              ? "Restore Product"
              : "Archive Product"}
          </Button>
        }
      />

      {error && <Alert variant="destructive">{error}</Alert>}
      {statusMsg && <Alert variant="success">{statusMsg}</Alert>}

      <TabsList className="w-full justify-start overflow-x-auto">
        <TabsTrigger
          active={activeTab === "overview"}
          onClick={() => setActiveTab("overview")}
        >
          Overview &amp; Media
        </TabsTrigger>
        <TabsTrigger
          active={activeTab === "materials"}
          onClick={() => setActiveTab("materials")}
        >
          Materials &amp; Specs ({detail.materials.length + detail.specifications.length})
        </TabsTrigger>
        <TabsTrigger
          active={activeTab === "classifications"}
          onClick={() => setActiveTab("classifications")}
        >
          HS / CN8 Codes ({detail.classifications.length})
        </TabsTrigger>
        <TabsTrigger
          active={activeTab === "trade"}
          onClick={() => setActiveTab("trade")}
        >
          Origin &amp; Compliance
        </TabsTrigger>
        <TabsTrigger
          active={activeTab === "activity"}
          onClick={() => setActiveTab("activity")}
        >
          Activity
        </TabsTrigger>
      </TabsList>

      {activeTab === "overview" && (
        <>

      {/* Product Overview & Inline Edit */}
      <Card>
        <CardHeader className="flex flex-row items-center justify-between space-y-0">
          <div className="flex items-center gap-2">
            <CardTitle>Product Information</CardTitle>
            <StatusBadge status={p.product_status} />
          </div>
          <Button
            type="button"
            variant="outline"
            size="sm"
            onClick={() => setEditing((prev) => !prev)}
          >
            {editing ? (
              <>
                <X className="h-3.5 w-3.5" />
                Cancel
              </>
            ) : (
              <>
                <Pencil className="h-3.5 w-3.5" />
                Edit Details
              </>
            )}
          </Button>
        </CardHeader>
        <CardContent>
          {editing ? (
            <form
              onSubmit={handleSaveBasicInfo}
              className="grid gap-3 sm:grid-cols-2"
            >
              <div>
                <label className="block text-xs font-medium text-[var(--muted-foreground)]">
                  Product Name *
                </label>
                <Input
                  required
                  value={editName}
                  onChange={(e) => setEditName(e.target.value)}
                  className="mt-1"
                />
              </div>
              <div>
                <label className="block text-xs font-medium text-[var(--muted-foreground)]">
                  SKU
                </label>
                <Input
                  value={editSku}
                  onChange={(e) => setEditSku(e.target.value)}
                  className="mt-1"
                />
              </div>
              <div>
                <label className="block text-xs font-medium text-[var(--muted-foreground)]">
                  Category
                </label>
                <Input
                  value={editCategory}
                  onChange={(e) => setEditCategory(e.target.value)}
                  className="mt-1"
                />
              </div>
              <div>
                <label className="block text-xs font-medium text-[var(--muted-foreground)]">
                  Status
                </label>
                <Select
                  value={editStatus}
                  onChange={(e) => setEditStatus(e.target.value)}
                  className="mt-1"
                >
                  <option value="DRAFT">DRAFT</option>
                  <option value="ACTIVE">ACTIVE</option>
                  <option value="ARCHIVED">ARCHIVED</option>
                </Select>
              </div>
              <div>
                <label className="block text-xs font-medium text-[var(--muted-foreground)]">
                  Country of Manufacture (ISO 2)
                </label>
                <Input
                  maxLength={2}
                  value={editMfgCountry}
                  onChange={(e) =>
                    setEditMfgCountry(e.target.value.toUpperCase())
                  }
                  className="mt-1"
                />
              </div>
              <div>
                <label className="block text-xs font-medium text-[var(--muted-foreground)]">
                  Claimed Country of Origin (ISO 2)
                </label>
                <Input
                  maxLength={2}
                  value={editClaimedOrigin}
                  onChange={(e) =>
                    setEditClaimedOrigin(e.target.value.toUpperCase())
                  }
                  className="mt-1"
                />
              </div>
              <div>
                <label className="block text-xs font-medium text-[var(--muted-foreground)]">
                  Brand Name
                </label>
                <Input
                  value={editBrand}
                  onChange={(e) => setEditBrand(e.target.value)}
                  className="mt-1"
                />
              </div>
              <div>
                <label className="block text-xs font-medium text-[var(--muted-foreground)]">
                  Model Number
                </label>
                <Input
                  value={editModel}
                  onChange={(e) => setEditModel(e.target.value)}
                  className="mt-1"
                />
              </div>
              <div className="sm:col-span-2">
                <label className="block text-xs font-medium text-[var(--muted-foreground)]">
                  Description
                </label>
                <Textarea
                  rows={2}
                  value={editDescription}
                  onChange={(e) => setEditDescription(e.target.value)}
                  className="mt-1"
                />
              </div>
              <div className="sm:col-span-2">
                <Button type="submit">Save Changes</Button>
              </div>
            </form>
          ) : (
            <dl className="grid gap-4 text-xs sm:grid-cols-3">
              <div>
                <dt className="text-[var(--muted-foreground)]">SKU</dt>
                <dd className="mt-0.5 font-mono font-medium">
                  {p.sku ?? "—"}
                </dd>
              </div>
              <div>
                <dt className="text-[var(--muted-foreground)]">Category</dt>
                <dd className="mt-0.5 font-medium">
                  {p.product_category ?? "—"}
                </dd>
              </div>
              <div>
                <dt className="text-[var(--muted-foreground)]">
                  Brand / Model
                </dt>
                <dd className="mt-0.5 font-medium">
                  {[p.brand_name, p.model_number].filter(Boolean).join(" · ") ||
                    "—"}
                </dd>
              </div>
              <div>
                <dt className="text-[var(--muted-foreground)]">
                  Manufacture Country
                </dt>
                <dd className="mt-0.5 font-medium">
                  {p.country_of_manufacture ?? "—"}
                </dd>
              </div>
              <div>
                <dt className="text-[var(--muted-foreground)]">
                  Claimed Origin
                </dt>
                <dd className="mt-0.5 font-medium">
                  {p.country_of_origin_claimed ?? "—"}
                </dd>
              </div>
              <div>
                <dt className="text-[var(--muted-foreground)]">
                  Data Completeness
                </dt>
                <dd className="mt-0.5 font-semibold tabular-nums">
                  {detail.completeness.score_pct}%
                  {detail.completeness.missing_items.length > 0 && (
                    <span className="ml-1 font-normal text-amber-700 dark:text-amber-400">
                      (Missing: {detail.completeness.missing_items.join(", ")})
                    </span>
                  )}
                </dd>
              </div>
              <div className="sm:col-span-3">
                <dt className="text-[var(--muted-foreground)]">Description</dt>
                <dd className="mt-0.5 text-sm">
                  {p.description || "No description provided."}
                </dd>
              </div>
            </dl>
          )}
        </CardContent>
      </Card>

      {/* Product Media Gallery & Drag-and-Drop Upload */}
      <Card>
        <CardHeader>
          <CardTitle>Product Media — Images &amp; Videos ({mediaDocs.length})</CardTitle>
        </CardHeader>
        <CardContent className="space-y-4">
          {mediaDocs.length > 0 && (
            <div className="grid gap-3 sm:grid-cols-3">
              {mediaDocs.map((doc) => (
                <div
                  key={doc.id}
                  className="overflow-hidden rounded-md border border-[var(--border)] bg-[var(--background)] p-2"
                >
                  {doc.signed_url && doc.mime_type.startsWith("video/") ? (
                    <video
                      src={doc.signed_url}
                      controls
                      className="h-40 w-full rounded object-cover"
                    />
                  ) : doc.signed_url && doc.mime_type.startsWith("image/") ? (
                    /* eslint-disable-next-line @next/next/no-img-element */
                    <img
                      src={doc.signed_url}
                      alt={doc.filename}
                      className="h-40 w-full rounded object-cover"
                    />
                  ) : (
                    <div className="flex h-24 items-center justify-center text-xs text-[var(--muted-foreground)]">
                      {doc.filename}
                    </div>
                  )}
                  <div className="mt-1.5 flex items-center justify-between text-[11px]">
                    <span className="truncate font-medium">{doc.filename}</span>
                    <Link
                      href={`/documents/${doc.id}`}
                      className="shrink-0 text-[var(--muted-foreground)] hover:underline"
                    >
                      Open
                    </Link>
                  </div>
                </div>
              ))}
            </div>
          )}

          <label
            onDragOver={(e) => {
              e.preventDefault();
              setDragActive(true);
            }}
            onDragLeave={() => setDragActive(false)}
            onDrop={(e) => {
              e.preventDefault();
              setDragActive(false);
              void handleMediaUpload(e.dataTransfer.files);
            }}
            className={`flex cursor-pointer flex-col items-center justify-center rounded-lg border-2 border-dashed px-4 py-5 text-center transition-colors ${
              dragActive
                ? "border-[var(--accent)] bg-[var(--muted)]"
                : "border-[var(--border)] hover:bg-[var(--muted)]/50"
            }`}
          >
            <ImagePlus className="h-5 w-5 text-[var(--muted-foreground)]" />
            <span className="mt-1.5 text-xs font-medium">
              {uploadingMedia
                ? "Uploading media..."
                : "Drag & drop product images or videos here, or click to upload"}
            </span>
            <input
              type="file"
              multiple
              accept="image/*,video/*"
              className="hidden"
              disabled={uploadingMedia}
              onChange={(e) => {
                void handleMediaUpload(e.target.files);
                e.target.value = "";
              }}
            />
          </label>
        </CardContent>
      </Card>
        </>
      )}

      {activeTab === "materials" && (
        <>
      {/* Materials & Composition */}
      <Card>
        <CardHeader className="flex flex-row items-center justify-between space-y-0">
          <CardTitle>
            Materials &amp; Composition (Total:{" "}
            <span className="tabular-nums">{detail.composition_total_pct}%</span>
            )
          </CardTitle>
          {detail.composition_is_complete_100 && (
            <StatusBadge status="CONFIRMED" />
          )}
        </CardHeader>
        <CardContent className="space-y-3">
          {detail.materials.length > 0 && (
            <ul className="divide-y divide-[var(--border)] text-xs">
              {detail.materials.map((m) => (
                <li
                  key={m.id}
                  className="flex items-center justify-between py-2"
                >
                  <span>
                    <strong className="font-medium">{m.material_name}</strong>
                    {m.origin_country && ` · Origin: ${m.origin_country}`}
                  </span>
                  <div className="flex items-center gap-3">
                    <span className="font-medium tabular-nums">
                      {m.percentage !== null ? `${m.percentage}%` : "—"}
                    </span>
                    <Button
                      type="button"
                      variant="ghost"
                      size="sm"
                      onClick={() => handleDeleteMaterial(m.id)}
                      className="h-7 px-2 text-rose-600 hover:text-rose-700"
                    >
                      <Trash2 className="h-3.5 w-3.5" />
                    </Button>
                  </div>
                </li>
              ))}
            </ul>
          )}

          <form
            onSubmit={handleAddMaterial}
            className="flex flex-wrap gap-2 pt-1"
          >
            <Input
              required
              placeholder="Material (e.g. Cotton)"
              value={matName}
              onChange={(e) => setMatName(e.target.value)}
              className="min-w-[160px] flex-1"
            />
            <Input
              type="number"
              placeholder="%"
              value={matPct}
              onChange={(e) => setMatPct(e.target.value)}
              className="w-24"
            />
            <Input
              maxLength={2}
              placeholder="Origin (IN)"
              value={matOrigin}
              onChange={(e) => setMatOrigin(e.target.value.toUpperCase())}
              className="w-28"
            />
            <Button type="submit" size="sm">
              Add Material
            </Button>
          </form>
        </CardContent>
      </Card>

      {/* Specifications */}
      <Card>
        <CardHeader>
          <CardTitle>Specifications</CardTitle>
        </CardHeader>
        <CardContent className="space-y-3">
          {detail.specifications.length > 0 && (
            <ul className="divide-y divide-[var(--border)] text-xs">
              {detail.specifications.map((s) => (
                <li
                  key={s.id}
                  className="flex items-center justify-between py-2"
                >
                  <span className="font-medium">{s.specification_name}</span>
                  <div className="flex items-center gap-3">
                    <span className="tabular-nums">
                      {s.specification_value} {s.unit ?? ""}
                    </span>
                    <Button
                      type="button"
                      variant="ghost"
                      size="sm"
                      onClick={() => handleDeleteSpec(s.id)}
                      className="h-7 px-2 text-rose-600 hover:text-rose-700"
                    >
                      <Trash2 className="h-3.5 w-3.5" />
                    </Button>
                  </div>
                </li>
              ))}
            </ul>
          )}

          <form onSubmit={handleAddSpec} className="flex flex-wrap gap-2 pt-1">
            <Input
              required
              placeholder="Spec name (e.g. GSM)"
              value={specName}
              onChange={(e) => setSpecName(e.target.value)}
              className="min-w-[140px] flex-1"
            />
            <Input
              required
              placeholder="Value"
              value={specVal}
              onChange={(e) => setSpecVal(e.target.value)}
              className="min-w-[120px] flex-1"
            />
            <Input
              placeholder="Unit"
              value={specUnit}
              onChange={(e) => setSpecUnit(e.target.value)}
              className="w-28"
            />
            <Button type="submit" size="sm">
              Add Spec
            </Button>
          </form>
        </CardContent>
      </Card>
        </>
      )}

      {activeTab === "classifications" && (
      <Card>
        <CardHeader>
          <CardTitle>HS / CN8 / ITC-HS Classifications</CardTitle>
        </CardHeader>
        <CardContent className="space-y-4">
          <Alert>
            <strong>How to fill Classifications:</strong> Use{" "}
            <span className="font-mono">EU_CN</span> (8 digits, e.g.{" "}
            <span className="font-mono">61091000</span> for cotton T-shirts) for
            EU imports, <span className="font-mono">ITC_HS</span> (8 digits, e.g.{" "}
            <span className="font-mono">61091000</span>) for Indian exports, or{" "}
            <span className="font-mono">HS</span> (6 digits, e.g.{" "}
            <span className="font-mono">610910</span>). Never assume ITC-HS and
            EU CN8 are identical for every product—verify before customs filing.
          </Alert>
          {detail.classifications.length > 0 && (
            <ul className="divide-y divide-[var(--border)] text-xs">
              {detail.classifications.map((c) => (
                <li
                  key={c.id}
                  className="flex items-center justify-between py-2"
                >
                  <span>
                    <strong>{c.jurisdiction}</strong> ·{" "}
                    {c.classification_system}:{" "}
                    <span className="font-mono font-semibold">
                      {c.classification_code ?? "—"}
                    </span>
                  </span>
                  <div className="flex items-center gap-2">
                    <StatusBadge status={c.classification_status} />
                    <Button
                      type="button"
                      variant="ghost"
                      size="sm"
                      onClick={() => handleDeleteClassification(c.id)}
                      className="h-7 px-2 text-rose-600 hover:text-rose-700"
                    >
                      <Trash2 className="h-3.5 w-3.5" />
                    </Button>
                  </div>
                </li>
              ))}
            </ul>
          )}

          <form
            onSubmit={handleAddClassification}
            className="flex flex-wrap gap-2 pt-1"
          >
            <Input
              maxLength={4}
              value={clsJurisdiction}
              onChange={(e) => setClsJurisdiction(e.target.value.toUpperCase())}
              className="w-24"
            />
            <Select
              value={clsSystem}
              onChange={(e) => setClsSystem(e.target.value)}
              className="w-36"
            >
              <option value="EU_CN">EU_CN</option>
              <option value="EU_TARIC">EU_TARIC</option>
              <option value="ITC_HS">ITC_HS</option>
              <option value="HS">HS</option>
            </Select>
            <Input
              required
              placeholder="Code (e.g. 61091000)"
              value={clsCode}
              onChange={(e) => setClsCode(e.target.value)}
              className="min-w-[160px] flex-1 font-mono"
            />
            <Button type="submit" size="sm">
              Add Code
            </Button>
          </form>
        </CardContent>
      </Card>
      )}

      {activeTab === "trade" && (
        <div className="grid gap-4 sm:grid-cols-2">
          <Card>
            <CardHeader>
              <CardTitle>Rules of Origin &amp; FTA Eligibility</CardTitle>
            </CardHeader>
            <CardContent className="space-y-3 text-xs text-[var(--muted-foreground)]">
              <p>
                Record manufacturing steps, supplier declarations, and evaluate
                India–EU FTA Chapter 3 origin eligibility (requires human review).
              </p>
              <Link href={`/products/${p.id}/origin`}>
                <Button size="sm">Open Origin Workspace →</Button>
              </Link>
            </CardContent>
          </Card>

          <Card>
            <CardHeader>
              <CardTitle>EU Product Compliance &amp; Testing</CardTitle>
            </CardHeader>
            <CardContent className="space-y-3 text-xs text-[var(--muted-foreground)]">
              <p>
                Review applicable EU textile rules (Reg 1007/2011, REACH, GPSR,
                VerpackG) and attach lab test records.
              </p>
              <Link href={`/products/${p.id}/compliance`}>
                <Button size="sm">Open Compliance Workspace →</Button>
              </Link>
            </CardContent>
          </Card>
        </div>
      )}

      {activeTab === "activity" && (
      <Card>
        <CardHeader>
          <CardTitle>Activity History</CardTitle>
        </CardHeader>
        <CardContent>
          {detail.audit_events.length === 0 ? (
            <p className="text-xs text-[var(--muted-foreground)]">
              No activity recorded yet.
            </p>
          ) : (
            <ul className="divide-y divide-[var(--border)] text-xs">
              {detail.audit_events.map((ev) => (
                <li
                  key={ev.id}
                  className="flex items-center justify-between py-1.5"
                >
                  <span className="font-medium">{ev.action}</span>
                  <span className="tabular-nums text-[var(--muted-foreground)]">
                    {new Date(ev.created_at).toLocaleString()}
                  </span>
                </li>
              ))}
            </ul>
          )}
        </CardContent>
      </Card>
      )}
    </div>
  );
}
