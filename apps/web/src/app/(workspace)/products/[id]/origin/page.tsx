"use client";

import { useCallback, useEffect, useState } from "react";
import { useParams } from "next/navigation";
import { apiFetch } from "@/lib/api";
import { getAccessToken, useActiveOrg } from "@/lib/use-active-org";

interface Agreement {
  id: string;
  agreement_name: string;
  legal_status: string;
}

interface ProcessingStep {
  id: string;
  process_name: string;
  performed_in_country: string | null;
}

interface OriginAssessment {
  id: string;
  assessment_version: number;
  assessment_status: string;
  tariff_eligibility_status: string;
  origin_eligibility_status: string;
  missing_information: string[];
  assessment_summary: string | null;
  review_status: string;
  created_at: string;
}

export default function ProductOriginPage() {
  const params = useParams<{ id: string }>();
  const { activeOrgId } = useActiveOrg();

  const [agreements, setAgreements] = useState<Agreement[]>([]);
  const [selectedAgreementId, setSelectedAgreementId] = useState("");
  const [originCountry, setOriginCountry] = useState("IN");
  const [destCountry, setDestCountry] = useState("DE");

  const [steps, setSteps] = useState<ProcessingStep[]>([]);
  const [stepName, setStepName] = useState("");
  const [stepCountry, setStepCountry] = useState("IN");

  const [assessments, setAssessments] = useState<OriginAssessment[]>([]);
  const [reviewComments, setReviewComments] = useState("");
  const [error, setError] = useState<string | null>(null);

  const loadAll = useCallback(async () => {
    if (!activeOrgId || !params.id) return;
    try {
      const token = await getAccessToken();
      const [ag, st, as] = await Promise.all([
        apiFetch<Agreement[]>("/v1/trade-intelligence/agreement-status", {
          accessToken: token,
        }).catch(() => []),
        apiFetch<ProcessingStep[]>(
          `/v1/organisations/${activeOrgId}/products/${params.id}/processing-steps`,
          { accessToken: token }
        ).catch(() => []),
        apiFetch<OriginAssessment[]>(
          `/v1/organisations/${activeOrgId}/products/${params.id}/origin-assessments`,
          { accessToken: token }
        ).catch(() => []),
      ]);
      setAgreements(ag);
      if (ag.length > 0 && !selectedAgreementId) {
        setSelectedAgreementId(ag[0].id);
      }
      setSteps(st);
      setAssessments(as);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to load origin data");
    }
  }, [activeOrgId, params.id, selectedAgreementId]);

  useEffect(() => {
    void loadAll();
  }, [loadAll]);

  async function handleAddStep(e: React.FormEvent) {
    e.preventDefault();
    if (!activeOrgId) return;
    setError(null);
    try {
      const token = await getAccessToken();
      await apiFetch(
        `/v1/organisations/${activeOrgId}/products/${params.id}/processing-steps`,
        {
          method: "POST",
          accessToken: token,
          body: JSON.stringify({
            process_name: stepName,
            performed_in_country: stepCountry || null,
          }),
        }
      );
      setStepName("");
      await loadAll();
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to add step");
    }
  }

  async function handleCreateAndEvaluate() {
    if (!activeOrgId || !selectedAgreementId) {
      setError("Select an organisation and trade agreement first.");
      return;
    }
    setError(null);
    try {
      const token = await getAccessToken();
      const created = await apiFetch<OriginAssessment>(
        `/v1/organisations/${activeOrgId}/products/${params.id}/origin-assessments`,
        {
          method: "POST",
          accessToken: token,
          body: JSON.stringify({
            agreement_id: selectedAgreementId,
            origin_country: originCountry,
            destination_country: destCountry,
          }),
        }
      );
      await apiFetch(
        `/v1/organisations/${activeOrgId}/origin-assessments/${created.id}/evaluate`,
        { method: "POST", accessToken: token }
      );
      await loadAll();
    } catch (err) {
      setError(err instanceof Error ? err.message : "Evaluation failed");
    }
  }

  async function handleRecordReview(assessmentId: string, approved: boolean) {
    if (!activeOrgId) return;
    const token = await getAccessToken();
    await apiFetch(
      `/v1/organisations/${activeOrgId}/origin-assessments/${assessmentId}/record-review`,
      {
        method: "POST",
        accessToken: token,
        body: JSON.stringify({ approved, comments: reviewComments || null }),
      }
    );
    setReviewComments("");
    await loadAll();
  }

  const latest = assessments[0] ?? null;

  return (
    <div className="space-y-6">
      <div>
        <h1 className="text-2xl font-semibold text-slate-900">
          Origin & FTA Eligibility
        </h1>
        <p className="text-sm text-slate-600">
          Preliminary evidence-based Rules of Origin assessment. Not an official customs ruling.
        </p>
      </div>

      {error && (
        <p className="rounded bg-red-50 px-4 py-2 text-xs text-red-700">
          {error}
        </p>
      )}

      {/* Section 1: Route & Agreement */}
      <div className="grid gap-3 rounded-lg border border-slate-200 bg-white p-5 sm:grid-cols-4">
        <div className="sm:col-span-2">
          <label className="block text-xs font-medium text-slate-700">
            Trade Agreement
          </label>
          <select
            value={selectedAgreementId}
            onChange={(e) => setSelectedAgreementId(e.target.value)}
            className="mt-1 w-full rounded-md border border-slate-300 px-3 py-2 text-sm"
          >
            {agreements.map((a) => (
              <option key={a.id} value={a.id}>
                {a.agreement_name} ({a.legal_status})
              </option>
            ))}
          </select>
        </div>
        <div>
          <label className="block text-xs font-medium text-slate-700">
            Export Country
          </label>
          <input
            maxLength={2}
            value={originCountry}
            onChange={(e) => setOriginCountry(e.target.value.toUpperCase())}
            className="mt-1 w-full rounded-md border border-slate-300 px-3 py-2 text-sm"
          />
        </div>
        <div>
          <label className="block text-xs font-medium text-slate-700">
            Destination Country
          </label>
          <input
            maxLength={2}
            value={destCountry}
            onChange={(e) => setDestCountry(e.target.value.toUpperCase())}
            className="mt-1 w-full rounded-md border border-slate-300 px-3 py-2 text-sm"
          />
        </div>
      </div>

      {/* Section 4: Processing Steps */}
      <div className="space-y-3 rounded-lg border border-slate-200 bg-white p-5">
        <h2 className="text-sm font-semibold text-slate-900">
          Manufacturing & Processing Steps
        </h2>
        <ul className="divide-y divide-slate-100 text-sm">
          {steps.map((s) => (
            <li key={s.id} className="flex justify-between py-1.5">
              <span>{s.process_name}</span>
              <span className="text-xs text-slate-500">
                {s.performed_in_country ?? "—"}
              </span>
            </li>
          ))}
        </ul>
        <form onSubmit={handleAddStep} className="flex gap-2">
          <input
            required
            placeholder="Process (e.g. Knitting, Dyeing, Making-up)"
            value={stepName}
            onChange={(e) => setStepName(e.target.value)}
            className="flex-1 rounded border border-slate-300 px-3 py-1.5 text-xs"
          />
          <input
            maxLength={2}
            placeholder="Country"
            value={stepCountry}
            onChange={(e) => setStepCountry(e.target.value.toUpperCase())}
            className="w-20 rounded border border-slate-300 px-2 py-1.5 text-xs"
          />
          <button
            type="submit"
            className="rounded bg-slate-900 px-3 py-1.5 text-xs font-medium text-white"
          >
            Add Step
          </button>
        </form>
      </div>

      {/* Run Assessment */}
      <div>
        <button
          type="button"
          onClick={handleCreateAndEvaluate}
          className="rounded-md bg-slate-900 px-4 py-2 text-sm font-medium text-white hover:bg-slate-800"
        >
          Run Preliminary Origin Assessment
        </button>
      </div>

      {/* Latest Result */}
      {latest && (
        <div className="space-y-4 rounded-lg border border-slate-200 bg-white p-5">
          <div className="flex flex-wrap items-center justify-between gap-2 border-b border-slate-100 pb-3">
            <span className="text-sm font-semibold">
              Version {latest.assessment_version} — {latest.assessment_status}
            </span>
            <span className="rounded bg-slate-100 px-2 py-0.5 text-xs">
              Review: {latest.review_status}
            </span>
          </div>

          <div className="grid gap-3 sm:grid-cols-2">
            <div className="rounded border border-slate-200 p-3">
              <p className="text-xs text-slate-500">Tariff Eligibility Status</p>
              <p className="text-sm font-medium">
                {latest.tariff_eligibility_status}
              </p>
            </div>
            <div className="rounded border border-slate-200 p-3">
              <p className="text-xs text-slate-500">Origin Eligibility Status</p>
              <p className="text-sm font-medium">
                {latest.origin_eligibility_status}
              </p>
            </div>
          </div>

          {Array.isArray(latest.missing_information) &&
            latest.missing_information.length > 0 && (
              <div>
                <p className="text-xs font-semibold text-amber-800">
                  Missing Information
                </p>
                <ul className="mt-1 list-disc pl-5 text-xs text-amber-700">
                  {latest.missing_information.map((m, idx) => (
                    <li key={idx}>{m}</li>
                  ))}
                </ul>
              </div>
            )}

          <div className="flex flex-wrap gap-2 border-t border-slate-100 pt-3">
            <input
              placeholder="Reviewer comments..."
              value={reviewComments}
              onChange={(e) => setReviewComments(e.target.value)}
              className="flex-1 rounded border border-slate-300 px-3 py-1.5 text-xs"
            />
            <button
              type="button"
              onClick={() => handleRecordReview(latest.id, true)}
              className="rounded bg-emerald-700 px-3 py-1.5 text-xs font-medium text-white"
            >
              Mark Reviewed
            </button>
            <button
              type="button"
              onClick={() => handleRecordReview(latest.id, false)}
              className="rounded bg-red-700 px-3 py-1.5 text-xs font-medium text-white"
            >
              Reject
            </button>
          </div>
        </div>
      )}
    </div>
  );
}
