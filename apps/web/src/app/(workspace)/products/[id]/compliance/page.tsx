"use client";

import { useCallback, useEffect, useState } from "react";
import { useParams } from "next/navigation";
import { apiFetch } from "@/lib/api";
import { getAccessToken, useActiveOrg } from "@/lib/use-active-org";

interface ComplianceAssessment {
  id: string;
  destination_country: string | null;
  assessment_status: string;
  overall_readiness: string;
  assessment_date: string;
  summary: string | null;
}

interface ComplianceItem {
  id: string;
  requirement_code: string | null;
  requirement_name: string | null;
  requirement_type: string | null;
  applicability_status: string;
  compliance_status: string;
  applicability_reason: string | null;
  source_url: string | null;
}

interface TestRecord {
  id: string;
  test_name: string;
  test_standard: string | null;
  testing_laboratory: string | null;
  test_result: string | null;
  verification_status: string;
}

export default function ProductCompliancePage() {
  const params = useParams<{ id: string }>();
  const { activeOrgId } = useActiveOrg();

  const [destCountry, setDestCountry] = useState("DE");
  const [fibrePct, setFibrePct] = useState("100");
  const [animalOrigin, setAnimalOrigin] = useState(false);
  const [metalTrims, setMetalTrims] = useState(false);
  const [hasPackaging, setHasPackaging] = useState(true);

  const [assessments, setAssessments] = useState<ComplianceAssessment[]>([]);
  const [items, setItems] = useState<ComplianceItem[]>([]);
  const [tests, setTests] = useState<TestRecord[]>([]);

  const [testName, setTestName] = useState("");
  const [testStandard, setTestStandard] = useState("");
  const [testLab, setTestLab] = useState("");
  const [testResult, setTestResult] = useState("");
  const [error, setError] = useState<string | null>(null);

  const loadAll = useCallback(async () => {
    if (!activeOrgId || !params.id) return;
    try {
      const token = await getAccessToken();
      const [as, tr] = await Promise.all([
        apiFetch<ComplianceAssessment[]>(
          `/v1/organisations/${activeOrgId}/products/${params.id}/compliance-assessments`,
          { accessToken: token }
        ).catch(() => []),
        apiFetch<TestRecord[]>(
          `/v1/organisations/${activeOrgId}/products/${params.id}/test-records`,
          { accessToken: token }
        ).catch(() => []),
      ]);
      setAssessments(as);
      setTests(tr);
      if (as.length > 0) {
        const detail = await apiFetch<{ items: ComplianceItem[] }>(
          `/v1/organisations/${activeOrgId}/compliance-assessments/${as[0].id}`,
          { accessToken: token }
        ).catch(() => ({ items: [] }));
        setItems(detail.items);
      }
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to load compliance");
    }
  }, [activeOrgId, params.id]);

  useEffect(() => {
    void loadAll();
  }, [loadAll]);

  async function handleRunCompliance(e: React.FormEvent) {
    e.preventDefault();
    if (!activeOrgId) {
      setError("Select or create an organisation first.");
      return;
    }
    setError(null);
    try {
      const token = await getAccessToken();
      const created = await apiFetch<ComplianceAssessment>(
        `/v1/organisations/${activeOrgId}/products/${params.id}/compliance-assessments`,
        {
          method: "POST",
          accessToken: token,
          body: JSON.stringify({ destination_country: destCountry }),
        }
      );
      await apiFetch(
        `/v1/organisations/${activeOrgId}/compliance-assessments/${created.id}/evaluate`,
        {
          method: "POST",
          accessToken: token,
          body: JSON.stringify({
            textile_fibre_pct: fibrePct ? Number(fibrePct) : null,
            has_animal_origin_parts: animalOrigin,
            has_metal_trims: metalTrims,
            has_packaging: hasPackaging,
          }),
        }
      );
      await loadAll();
    } catch (err) {
      setError(err instanceof Error ? err.message : "Evaluation failed");
    }
  }

  async function handleAddTest(e: React.FormEvent) {
    e.preventDefault();
    if (!activeOrgId) return;
    setError(null);
    try {
      const token = await getAccessToken();
      await apiFetch(
        `/v1/organisations/${activeOrgId}/products/${params.id}/test-records`,
        {
          method: "POST",
          accessToken: token,
          body: JSON.stringify({
            test_name: testName,
            test_standard: testStandard || null,
            testing_laboratory: testLab || null,
            test_result: testResult || null,
          }),
        }
      );
      setTestName("");
      setTestStandard("");
      setTestLab("");
      setTestResult("");
      await loadAll();
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to add test record");
    }
  }

  async function handleDeleteTest(testId: string) {
    if (!activeOrgId) return;
    setError(null);
    try {
      const token = await getAccessToken();
      await apiFetch(
        `/v1/organisations/${activeOrgId}/test-records/${testId}`,
        { method: "DELETE", accessToken: token }
      );
      await loadAll();
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to remove test record");
    }
  }

  const latest = assessments[0] ?? null;

  return (
    <div className="space-y-6">
      <div>
        <h1 className="text-2xl font-semibold text-slate-900">
          Product Compliance & Testing
        </h1>
        <p className="text-sm text-slate-600">
          Identify applicable EU regulatory requirements, attach test records, and track documentation readiness.
        </p>
      </div>

      {error && (
        <p className="rounded bg-red-50 px-4 py-2 text-xs text-red-700">
          {error}
        </p>
      )}

      <form
        onSubmit={handleRunCompliance}
        className="grid gap-4 rounded-lg border border-slate-200 bg-white p-5 sm:grid-cols-4"
      >
        <div>
          <label className="block text-xs font-medium text-slate-700">
            Destination Market
          </label>
          <input
            maxLength={2}
            value={destCountry}
            onChange={(e) => setDestCountry(e.target.value.toUpperCase())}
            className="mt-1 w-full rounded border border-slate-300 px-3 py-1.5 text-sm"
          />
        </div>
        <div>
          <label className="block text-xs font-medium text-slate-700">
            Textile Fibre %
          </label>
          <input
            type="number"
            min="0"
            max="100"
            value={fibrePct}
            onChange={(e) => setFibrePct(e.target.value)}
            className="mt-1 w-full rounded border border-slate-300 px-3 py-1.5 text-sm"
          />
        </div>
        <div className="flex flex-col justify-center gap-1.5 text-xs">
          <label className="inline-flex items-center gap-2">
            <input
              type="checkbox"
              checked={animalOrigin}
              onChange={(e) => setAnimalOrigin(e.target.checked)}
            />
            Animal-origin parts
          </label>
          <label className="inline-flex items-center gap-2">
            <input
              type="checkbox"
              checked={metalTrims}
              onChange={(e) => setMetalTrims(e.target.checked)}
            />
            Metal trims
          </label>
          <label className="inline-flex items-center gap-2">
            <input
              type="checkbox"
              checked={hasPackaging}
              onChange={(e) => setHasPackaging(e.target.checked)}
            />
            Retail/shipment packaging
          </label>
        </div>
        <div className="flex items-end">
          <button
            type="submit"
            className="w-full rounded-md bg-slate-900 px-4 py-2 text-sm font-medium text-white hover:bg-slate-800"
          >
            Evaluate Requirements
          </button>
        </div>
      </form>

      {latest && (
        <div className="space-y-4 rounded-lg border border-slate-200 bg-white p-5">
          <div className="flex flex-wrap items-center justify-between gap-2 border-b border-slate-100 pb-3">
            <span className="text-sm font-semibold">
              Readiness: {latest.overall_readiness} ({latest.assessment_status})
            </span>
            <span className="text-xs text-slate-500">
              Documentation readiness is not official regulatory approval
            </span>
          </div>
          <div className="space-y-2.5">
            {items.map((item) => (
              <div
                key={item.id}
                className="rounded border border-slate-200 p-3 text-xs"
              >
                <div className="flex flex-wrap items-center justify-between gap-2">
                  <strong className="text-sm text-slate-900">
                    {item.requirement_name}
                  </strong>
                  <div className="flex gap-1.5">
                    <span className="rounded bg-slate-100 px-2 py-0.5">
                      {item.requirement_type}
                    </span>
                    <span className="rounded bg-slate-100 px-2 py-0.5 font-medium">
                      {item.applicability_status}
                    </span>
                  </div>
                </div>
                <p className="mt-1 text-slate-600">{item.applicability_reason}</p>
                {item.source_url && (
                  <a
                    href={item.source_url}
                    target="_blank"
                    rel="noreferrer"
                    className="mt-1 inline-block underline text-slate-500"
                  >
                    Official Source
                  </a>
                )}
              </div>
            ))}
          </div>
        </div>
      )}

      {/* Test Records */}
      <div className="space-y-3 rounded-lg border border-slate-200 bg-white p-5">
        <h2 className="text-sm font-semibold text-slate-900">
          Laboratory Test Records
        </h2>
        <form onSubmit={handleAddTest} className="grid gap-2 sm:grid-cols-5">
          <input
            required
            placeholder="Test name (e.g. Azo Dyes)"
            value={testName}
            onChange={(e) => setTestName(e.target.value)}
            className="rounded border border-slate-300 px-2.5 py-1.5 text-xs"
          />
          <input
            placeholder="Standard (e.g. EN 1811)"
            value={testStandard}
            onChange={(e) => setTestStandard(e.target.value)}
            className="rounded border border-slate-300 px-2.5 py-1.5 text-xs"
          />
          <input
            placeholder="Laboratory (e.g. SGS)"
            value={testLab}
            onChange={(e) => setTestLab(e.target.value)}
            className="rounded border border-slate-300 px-2.5 py-1.5 text-xs"
          />
          <input
            placeholder="Result (PASS / FAIL)"
            value={testResult}
            onChange={(e) => setTestResult(e.target.value)}
            className="rounded border border-slate-300 px-2.5 py-1.5 text-xs"
          />
          <button
            type="submit"
            className="rounded bg-slate-900 px-3 py-1.5 text-xs font-medium text-white"
          >
            Add Test Record
          </button>
        </form>
        {tests.length > 0 && (
          <ul className="divide-y divide-slate-100 text-xs">
            {tests.map((t) => (
              <li key={t.id} className="flex items-center justify-between gap-2 py-2">
                <span>
                  <strong>{t.test_name}</strong>{" "}
                  {t.test_standard ? `(${t.test_standard})` : ""} ·{" "}
                  {t.testing_laboratory ?? "Lab not specified"}
                </span>
                <div className="flex items-center gap-2">
                  <span className="rounded bg-slate-100 px-2 py-0.5">
                    {t.test_result ?? t.verification_status}
                  </span>
                  <button
                    type="button"
                    onClick={() => handleDeleteTest(t.id)}
                    className="rounded px-2 py-0.5 text-rose-600 hover:bg-rose-50"
                  >
                    Remove
                  </button>
                </div>
              </li>
            ))}
          </ul>
        )}
      </div>
    </div>
  );
}
