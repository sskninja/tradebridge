"use client";

import { useCallback, useEffect, useState } from "react";
import Link from "next/link";
import { apiFetch } from "@/lib/api";
import { createClient } from "@/lib/supabase/client";
import { getAccessToken, useActiveOrg } from "@/lib/use-active-org";

const DOCUMENT_TYPES = [
  { value: "COMMERCIAL_INVOICE", label: "Commercial Invoice" },
  { value: "PROFORMA_INVOICE", label: "Proforma Invoice" },
  { value: "PACKING_LIST", label: "Packing List" },
  { value: "PURCHASE_ORDER", label: "Purchase Order" },
  { value: "BILL_OF_LADING", label: "Bill of Lading" },
  { value: "AIR_WAYBILL", label: "Air Waybill" },
  { value: "CERTIFICATE_OF_ORIGIN", label: "Certificate of Origin" },
  { value: "SUPPLIER_DECLARATION", label: "Supplier Declaration" },
  { value: "PRODUCT_SPECIFICATION", label: "Product Specification" },
  { value: "TEST_REPORT", label: "Test Report" },
  { value: "CUSTOMS_DECLARATION", label: "Customs Declaration" },
  { value: "OTHER", label: "Other" },
];

interface DocumentRecord {
  id: string;
  original_filename: string | null;
  display_name: string | null;
  document_type: string;
  size_bytes: number;
  processing_status: string;
  created_at: string;
}

async function computeSha256(file: File): Promise<string> {
  const buf = await file.arrayBuffer();
  const hash = await crypto.subtle.digest("SHA-256", buf);
  return Array.from(new Uint8Array(hash))
    .map((b) => b.toString(16).padStart(2, "0"))
    .join("");
}

export default function DocumentsPage() {
  const { activeOrgId } = useActiveOrg();
  const [docs, setDocs] = useState<DocumentRecord[]>([]);
  const [search, setSearch] = useState("");
  const [typeFilter, setTypeFilter] = useState("");
  const [statusFilter, setStatusFilter] = useState("");

  const [docType, setDocType] = useState("COMMERCIAL_INVOICE");
  const [displayName, setDisplayName] = useState("");
  const [file, setFile] = useState<File | null>(null);
  const [uploading, setUploading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const loadDocs = useCallback(async () => {
    if (!activeOrgId) return;
    try {
      const token = await getAccessToken();
      const params = new URLSearchParams();
      if (search.trim()) params.set("search", search.trim());
      if (typeFilter) params.set("document_type", typeFilter);
      if (statusFilter) params.set("processing_status", statusFilter);

      const rows = await apiFetch<DocumentRecord[]>(
        `/v1/organisations/${activeOrgId}/documents?${params.toString()}`,
        { accessToken: token }
      );
      setDocs(rows);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to load documents");
    }
  }, [activeOrgId, search, typeFilter, statusFilter]);

  useEffect(() => {
    void loadDocs();
  }, [loadDocs]);

  async function handleUpload(e: React.FormEvent) {
    e.preventDefault();
    if (!activeOrgId) {
      setError("Select or create an organisation first.");
      return;
    }
    if (!file) {
      setError("Select a PDF, PNG, JPEG, CSV, or XLSX file.");
      return;
    }
    setError(null);
    setUploading(true);
    try {
      const checksum = await computeSha256(file);
      const storagePath = `${activeOrgId}/${Date.now()}-${file.name}`;
      const supabase = createClient();
      const { error: uploadErr } = await supabase.storage
        .from("trade-documents")
        .upload(storagePath, file, { upsert: false });

      if (uploadErr) {
        throw new Error(uploadErr.message);
      }

      const token = await getAccessToken();
      await apiFetch(`/v1/organisations/${activeOrgId}/documents`, {
        method: "POST",
        accessToken: token,
        body: JSON.stringify({
          filename: file.name,
          display_name: displayName || null,
          document_type: docType,
          storage_path: storagePath,
          mime_type: file.type || "application/pdf",
          size_bytes: file.size,
          checksum,
        }),
      });
      setFile(null);
      setDisplayName("");
      await loadDocs();
    } catch (err) {
      setError(err instanceof Error ? err.message : "Upload failed");
    } finally {
      setUploading(false);
    }
  }

  return (
    <div className="space-y-6">
      <div>
        <h1 className="text-2xl font-semibold text-slate-900">Documents</h1>
        <p className="text-sm text-slate-600">
          Private organisation document library with immutable versioning and reviewable OCR extraction. Files are not malware-scanned.
        </p>
      </div>

      {/* Upload Form */}
      <form
        onSubmit={handleUpload}
        className="grid gap-3 rounded-lg border border-slate-200 bg-white p-5 sm:grid-cols-4"
      >
        <div>
          <label className="block text-xs font-medium text-slate-700">
            Document Type
          </label>
          <select
            value={docType}
            onChange={(e) => setDocType(e.target.value)}
            className="mt-1 w-full rounded border border-slate-300 px-3 py-2 text-sm"
          >
            {DOCUMENT_TYPES.map((t) => (
              <option key={t.value} value={t.value}>
                {t.label}
              </option>
            ))}
          </select>
        </div>

        <div>
          <label className="block text-xs font-medium text-slate-700">
            Display Name (Optional)
          </label>
          <input
            type="text"
            value={displayName}
            onChange={(e) => setDisplayName(e.target.value)}
            placeholder="e.g. Inv-2026-001"
            className="mt-1 w-full rounded border border-slate-300 px-3 py-2 text-sm"
          />
        </div>

        <div>
          <label className="block text-xs font-medium text-slate-700">
            File (PDF, PNG, JPG, CSV, XLSX)
          </label>
          <input
            type="file"
            accept=".pdf,.png,.jpg,.jpeg,.csv,.xlsx"
            onChange={(e) => setFile(e.target.files?.[0] ?? null)}
            className="mt-1 w-full text-xs text-slate-600"
          />
        </div>

        <div className="flex items-end">
          <button
            type="submit"
            disabled={uploading}
            className="w-full rounded-md bg-slate-900 px-4 py-2 text-sm font-medium text-white hover:bg-slate-800 disabled:opacity-50"
          >
            {uploading ? "Uploading..." : "Upload Document"}
          </button>
        </div>

        {error && (
          <p className="sm:col-span-4 rounded bg-red-50 px-3 py-2 text-xs text-red-700">
            {error}
          </p>
        )}
      </form>

      {/* Filters */}
      <div className="grid gap-3 rounded-lg border border-slate-200 bg-white p-4 sm:grid-cols-3">
        <input
          value={search}
          onChange={(e) => setSearch(e.target.value)}
          placeholder="Search filename..."
          className="rounded border border-slate-300 px-3 py-2 text-sm"
        />
        <select
          value={typeFilter}
          onChange={(e) => setTypeFilter(e.target.value)}
          className="rounded border border-slate-300 px-3 py-2 text-sm"
        >
          <option value="">All Document Types</option>
          {DOCUMENT_TYPES.map((t) => (
            <option key={t.value} value={t.value}>
              {t.label}
            </option>
          ))}
        </select>
        <select
          value={statusFilter}
          onChange={(e) => setStatusFilter(e.target.value)}
          className="rounded border border-slate-300 px-3 py-2 text-sm"
        >
          <option value="">All Processing Statuses</option>
          <option value="UPLOADED">UPLOADED</option>
          <option value="EXTRACTION_NOT_CONFIGURED">EXTRACTION_NOT_CONFIGURED</option>
          <option value="EXTRACTED_PENDING_REVIEW">EXTRACTED_PENDING_REVIEW</option>
          <option value="REVIEWED">REVIEWED</option>
        </select>
      </div>

      {/* Document Table */}
      <div className="rounded-lg border border-slate-200 bg-white p-5">
        {docs.length === 0 ? (
          <p className="text-sm text-slate-500">
            No documents found. Upload a document to your private{" "}
            <code className="rounded bg-slate-100 px-1">trade-documents</code>{" "}
            bucket above.
          </p>
        ) : (
          <table className="w-full text-left text-sm">
            <thead className="border-b border-slate-200 text-xs text-slate-500">
              <tr>
                <th className="py-2">Name</th>
                <th className="py-2">Type</th>
                <th className="py-2">Size</th>
                <th className="py-2">Status</th>
                <th className="py-2">Uploaded</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-slate-100">
              {docs.map((d) => (
                <tr key={d.id}>
                  <td className="py-2.5 font-medium text-slate-900">
                    <Link href={`/documents/${d.id}`} className="hover:underline">
                      {d.display_name || d.original_filename}
                    </Link>
                  </td>
                  <td className="py-2.5 text-xs text-slate-600">
                    {d.document_type}
                  </td>
                  <td className="py-2.5 text-xs text-slate-600">
                    {Math.round(d.size_bytes / 1024)} KB
                  </td>
                  <td className="py-2.5">
                    <span className="rounded bg-slate-100 px-2 py-0.5 text-xs">
                      {d.processing_status}
                    </span>
                  </td>
                  <td className="py-2.5 text-xs text-slate-500">
                    {new Date(d.created_at).toLocaleDateString()}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </div>
    </div>
  );
}
