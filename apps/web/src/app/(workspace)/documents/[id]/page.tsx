"use client";

import { useCallback, useEffect, useState } from "react";
import { useParams } from "next/navigation";
import { apiFetch } from "@/lib/api";
import { createClient } from "@/lib/supabase/client";
import { getAccessToken, useActiveOrg } from "@/lib/use-active-org";

interface DocumentDetailResponse {
  document: {
    id: string;
    original_filename: string | null;
    display_name: string | null;
    document_type: string;
    mime_type: string;
    size_bytes: number;
    checksum: string | null;
    storage_bucket: string;
    storage_path: string;
    processing_status: string;
  };
  versions: Array<{
    id: string;
    version_number: number;
    storage_path: string;
    file_size_bytes: number | null;
    created_at: string;
  }>;
  latest_extraction: {
    id: string;
    provider_name: string;
    extraction_status: string;
    extracted_fields: Record<string, unknown>;
    user_corrections: Record<string, unknown>;
    review_status: string;
    error_message: string | null;
  } | null;
  malware_scan_note: string;
}

export default function DocumentDetailPage() {
  const params = useParams<{ id: string }>();
  const { activeOrgId } = useActiveOrg();
  const [detail, setDetail] = useState<DocumentDetailResponse | null>(null);
  const [newFile, setNewFile] = useState<File | null>(null);
  const [correctionsText, setCorrectionsText] = useState("{}");
  const [error, setError] = useState<string | null>(null);

  const loadDetail = useCallback(async () => {
    if (!activeOrgId || !params.id) return;
    try {
      const token = await getAccessToken();
      const data = await apiFetch<DocumentDetailResponse>(
        `/v1/organisations/${activeOrgId}/documents/${params.id}`,
        { accessToken: token }
      );
      setDetail(data);
      if (data.latest_extraction) {
        setCorrectionsText(
          JSON.stringify(data.latest_extraction.user_corrections, null, 2)
        );
      }
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to load document");
    }
  }, [activeOrgId, params.id]);

  useEffect(() => {
    void loadDetail();
  }, [loadDetail]);

  async function handleDownload(storagePath?: string) {
    if (!activeOrgId || !detail) return;
    setError(null);
    try {
      const token = await getAccessToken();
      const info = await apiFetch<{
        storage_bucket: string;
        storage_path: string;
        signed_url_ttl_seconds: number;
      }>(`/v1/organisations/${activeOrgId}/documents/${detail.document.id}/download`, {
        accessToken: token,
      });

      const supabase = createClient();
      const { data, error: signErr } = await supabase.storage
        .from(info.storage_bucket)
        .createSignedUrl(storagePath ?? info.storage_path, info.signed_url_ttl_seconds);

      if (signErr || !data?.signedUrl) {
        throw new Error(signErr?.message || "Could not generate signed URL");
      }
      window.open(data.signedUrl, "_blank", "noopener,noreferrer");
    } catch (err) {
      setError(err instanceof Error ? err.message : "Download failed");
    }
  }

  async function handleUploadVersion(e: React.FormEvent) {
    e.preventDefault();
    if (!activeOrgId || !detail || !newFile) return;
    setError(null);
    try {
      const storagePath = `${activeOrgId}/${Date.now()}-${newFile.name}`;
      const supabase = createClient();
      const { error: uploadErr } = await supabase.storage
        .from("trade-documents")
        .upload(storagePath, newFile, { upsert: false });
      if (uploadErr) throw new Error(uploadErr.message);

      const token = await getAccessToken();
      await apiFetch(
        `/v1/organisations/${activeOrgId}/documents/${detail.document.id}/versions`,
        {
          method: "POST",
          accessToken: token,
          body: JSON.stringify({
            filename: newFile.name,
            storage_path: storagePath,
            mime_type: newFile.type || "application/pdf",
            size_bytes: newFile.size,
          }),
        }
      );
      setNewFile(null);
      await loadDetail();
    } catch (err) {
      setError(err instanceof Error ? err.message : "Version upload failed");
    }
  }

  async function handleRunExtraction() {
    if (!activeOrgId || !detail) return;
    setError(null);
    try {
      const token = await getAccessToken();
      await apiFetch(
        `/v1/organisations/${activeOrgId}/documents/${detail.document.id}/extract`,
        { method: "POST", accessToken: token }
      );
      await loadDetail();
    } catch (err) {
      setError(err instanceof Error ? err.message : "Extraction failed");
    }
  }

  async function handleReviewExtraction(approved: boolean) {
    if (!activeOrgId || !detail) return;
    setError(null);
    try {
      const parsed = JSON.parse(correctionsText);
      const token = await getAccessToken();
      await apiFetch(
        `/v1/organisations/${activeOrgId}/documents/${detail.document.id}/extraction/review`,
        {
          method: "POST",
          accessToken: token,
          body: JSON.stringify({ user_corrections: parsed, approved }),
        }
      );
      await loadDetail();
    } catch (err) {
      setError(err instanceof Error ? err.message : "Review failed");
    }
  }

  if (!detail) {
    return (
      <p className="text-sm text-slate-500">
        {error ?? "Loading document..."}
      </p>
    );
  }

  const { document: doc, versions, latest_extraction: ext } = detail;

  return (
    <div className="space-y-6">
      <div className="flex flex-wrap items-center justify-between gap-4">
        <div>
          <h1 className="text-2xl font-semibold text-slate-900">
            {doc.display_name || doc.original_filename}
          </h1>
          <p className="text-xs text-slate-600">
            {doc.document_type} · {doc.mime_type} · {Math.round(doc.size_bytes / 1024)} KB ·{" "}
            {detail.malware_scan_note}
          </p>
        </div>
        <button
          type="button"
          onClick={() => handleDownload()}
          className="rounded-md bg-slate-900 px-4 py-2 text-sm font-medium text-white hover:bg-slate-800"
        >
          Download (Signed URL)
        </button>
      </div>

      {error && (
        <p className="rounded bg-red-50 px-4 py-2 text-xs text-red-700">
          {error}
        </p>
      )}

      {/* Version History */}
      <div className="space-y-3 rounded-lg border border-slate-200 bg-white p-5">
        <h2 className="text-sm font-semibold text-slate-900">
          Immutable Version History
        </h2>
        <ul className="divide-y divide-slate-100 text-xs">
          {versions.map((v) => (
            <li key={v.id} className="flex items-center justify-between py-2">
              <span>
                <strong>v{v.version_number}</strong> ·{" "}
                {new Date(v.created_at).toLocaleString()}
              </span>
              <button
                type="button"
                onClick={() => handleDownload(v.storage_path)}
                className="underline text-slate-700"
              >
                Download v{v.version_number}
              </button>
            </li>
          ))}
        </ul>
        <form onSubmit={handleUploadVersion} className="flex flex-wrap gap-2 pt-2">
          <input
            type="file"
            accept=".pdf,.png,.jpg,.jpeg,.csv,.xlsx"
            onChange={(e) => setNewFile(e.target.files?.[0] ?? null)}
            className="text-xs text-slate-600"
          />
          <button
            type="submit"
            disabled={!newFile}
            className="rounded bg-slate-900 px-3 py-1.5 text-xs font-medium text-white disabled:opacity-40"
          >
            Upload New Version
          </button>
        </form>
      </div>

      {/* OCR Extraction & Manual Review */}
      <div className="space-y-3 rounded-lg border border-slate-200 bg-white p-5">
        <div className="flex items-center justify-between">
          <h2 className="text-sm font-semibold text-slate-900">
            OCR Extraction & Manual Review
          </h2>
          <button
            type="button"
            onClick={handleRunExtraction}
            className="rounded border border-slate-300 px-3 py-1.5 text-xs font-medium"
          >
            Run Extraction
          </button>
        </div>

        {ext ? (
          <div className="space-y-3 text-xs">
            <p>
              Provider: <strong>{ext.provider_name}</strong> · Status:{" "}
              <strong>{ext.extraction_status}</strong> · Review:{" "}
              <strong>{ext.review_status}</strong>
            </p>
            {ext.error_message && (
              <p className="rounded bg-amber-50 p-2 text-amber-800">
                {ext.error_message}
              </p>
            )}
            <label className="block font-medium text-slate-700">
              Manual Corrections / Verified Fields (JSON)
            </label>
            <textarea
              rows={5}
              value={correctionsText}
              onChange={(e) => setCorrectionsText(e.target.value)}
              className="w-full rounded border border-slate-300 p-2 font-mono text-xs"
            />
            <div className="flex gap-2">
              <button
                type="button"
                onClick={() => handleReviewExtraction(true)}
                className="rounded bg-emerald-700 px-3 py-1.5 text-xs font-medium text-white"
              >
                Accept Reviewed Fields
              </button>
              <button
                type="button"
                onClick={() => handleReviewExtraction(false)}
                className="rounded bg-red-700 px-3 py-1.5 text-xs font-medium text-white"
              >
                Reject
              </button>
            </div>
          </div>
        ) : (
          <p className="text-xs text-slate-500">
            Extraction has not been run for this document yet.
          </p>
        )}
      </div>
    </div>
  );
}
