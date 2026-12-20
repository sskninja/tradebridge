"use client";

import { useCallback, useEffect, useState } from "react";
import { apiFetch } from "@/lib/api";
import { createClient } from "@/lib/supabase/client";
import { getAccessToken, useActiveOrg } from "@/lib/use-active-org";

interface DocumentRecord {
  id: string;
  category: string;
  filename: string;
  mime_type: string;
  size_bytes: number;
  verification_status: string;
  expiry_date: string | null;
}

export default function DocumentsPage() {
  const { orgs, activeOrgId, setActiveOrgId } = useActiveOrg();
  const [docs, setDocs] = useState<DocumentRecord[]>([]);
  const [category, setCategory] = useState("COMMERCIAL_INVOICE");
  const [file, setFile] = useState<File | null>(null);
  const [expiryDate, setExpiryDate] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [uploading, setUploading] = useState(false);

  const loadDocs = useCallback(async () => {
    if (!activeOrgId) return;
    try {
      const token = await getAccessToken();
      const rows = await apiFetch<DocumentRecord[]>(
        `/api/v1/organisations/${activeOrgId}/documents`,
        { accessToken: token }
      );
      setDocs(rows);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to load documents");
    }
  }, [activeOrgId]);

  useEffect(() => {
    void loadDocs();
  }, [loadDocs]);

  async function handleUpload(e: React.FormEvent) {
    e.preventDefault();
    if (!activeOrgId) {
      setError("Create or select an organisation in Settings first.");
      return;
    }
    if (!file) {
      setError("Choose a PDF, PNG, JPEG, or CSV file to upload.");
      return;
    }
    setError(null);
    setUploading(true);
    try {
      const supabase = createClient();
      const storagePath = `${activeOrgId}/${Date.now()}-${file.name}`;
      const { error: uploadErr } = await supabase.storage
        .from("trade-documents")
        .upload(storagePath, file, { upsert: false });

      if (uploadErr) {
        throw new Error(uploadErr.message);
      }

      const token = await getAccessToken();
      await apiFetch(`/api/v1/organisations/${activeOrgId}/documents`, {
        method: "POST",
        accessToken: token,
        body: JSON.stringify({
          category,
          filename: file.name,
          storage_path: storagePath,
          mime_type: file.type || "application/pdf",
          size_bytes: file.size,
          expiry_date: expiryDate || null,
        }),
      });
      setFile(null);
      setExpiryDate("");
      await loadDocs();
    } catch (err) {
      setError(err instanceof Error ? err.message : "Upload failed");
    } finally {
      setUploading(false);
    }
  }

  return (
    <div className="space-y-6">
      <div className="flex flex-wrap items-center justify-between gap-4">
        <div>
          <h1 className="text-2xl font-semibold text-slate-900">Documents</h1>
          <p className="text-sm text-slate-600">
            Private storage for invoices, packing lists, supplier declarations, and lab test reports.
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
        onSubmit={handleUpload}
        className="grid gap-4 rounded-lg border border-slate-200 bg-white p-5 sm:grid-cols-4"
      >
        <div>
          <label className="block text-xs font-medium text-slate-700">
            Category
          </label>
          <select
            value={category}
            onChange={(e) => setCategory(e.target.value)}
            className="mt-1 w-full rounded-md border border-slate-300 px-3 py-2 text-sm"
          >
            <option value="COMMERCIAL_INVOICE">Commercial Invoice</option>
            <option value="PACKING_LIST">Packing List</option>
            <option value="PURCHASE_ORDER">Purchase Order</option>
            <option value="SUPPLIER_DECLARATION">Supplier Declaration</option>
            <option value="CERTIFICATE">Certificate</option>
            <option value="TEST_REPORT">Test Report</option>
            <option value="SHIPPING_DOCUMENT">Shipping Document</option>
          </select>
        </div>

        <div>
          <label className="block text-xs font-medium text-slate-700">
            File (PDF, PNG, JPEG, CSV)
          </label>
          <input
            type="file"
            accept=".pdf,.png,.jpg,.jpeg,.csv"
            onChange={(e) => setFile(e.target.files?.[0] ?? null)}
            className="mt-1 w-full text-xs text-slate-600"
          />
        </div>

        <div>
          <label className="block text-xs font-medium text-slate-700">
            Expiry Date (Optional)
          </label>
          <input
            type="date"
            value={expiryDate}
            onChange={(e) => setExpiryDate(e.target.value)}
            className="mt-1 w-full rounded-md border border-slate-300 px-3 py-2 text-sm"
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
          <p className="sm:col-span-4 rounded-md bg-red-50 px-3 py-2 text-xs text-red-700">
            {error}
          </p>
        )}
      </form>

      <div className="rounded-lg border border-slate-200 bg-white p-5">
        <h2 className="text-sm font-semibold text-slate-900">
          Uploaded Documents
        </h2>
        {docs.length === 0 ? (
          <p className="mt-3 text-sm text-slate-500">
            No documents uploaded yet. Create a private bucket named{" "}
            <code className="rounded bg-slate-100 px-1">trade-documents</code>{" "}
            in Supabase Storage before uploading.
          </p>
        ) : (
          <table className="mt-3 w-full text-left text-sm">
            <thead className="border-b border-slate-200 text-xs text-slate-500">
              <tr>
                <th className="py-2">Filename</th>
                <th className="py-2">Category</th>
                <th className="py-2">Status</th>
                <th className="py-2">Expiry</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-slate-100">
              {docs.map((d) => (
                <tr key={d.id}>
                  <td className="py-2 font-medium text-slate-900">
                    {d.filename}
                  </td>
                  <td className="py-2 text-slate-600">{d.category}</td>
                  <td className="py-2 text-slate-600">
                    {d.verification_status}
                  </td>
                  <td className="py-2 text-slate-600">
                    {d.expiry_date ?? "—"}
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
