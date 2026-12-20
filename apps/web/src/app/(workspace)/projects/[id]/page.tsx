"use client";

import { useCallback, useEffect, useState } from "react";
import { useParams } from "next/navigation";
import { apiFetch } from "@/lib/api";
import { getAccessToken, useActiveOrg } from "@/lib/use-active-org";

interface ProjectView {
  id: string;
  project_reference: string | null;
  title: string;
  trade_direction: string;
  destination_country: string | null;
  currency: string;
  status: string;
}

interface ProductLine {
  id: string;
  description: string;
  quantity: number;
  unit: string;
  target_unit_price: number | null;
  currency: string;
}

interface Participant {
  id: string;
  organisation_id: string;
  organisation_name: string | null;
  invitation_status: string;
}

interface Rfq {
  id: string;
  rfq_reference: string;
  supplier_organisation_id: string;
  status: string;
}

interface ComparisonResponse {
  has_mixed_currencies: boolean;
  rows: Array<{
    quotation_id: string;
    quotation_reference: string;
    supplier_name: string | null;
    currency: string;
    total_amount: number;
    shipping_estimate: number | null;
    incoterm: string | null;
    lead_time_days: number | null;
    moq: number | null;
    status: string;
    warnings: string[];
  }>;
}

interface PurchaseOrder {
  id: string;
  reference_no: string;
  currency: string;
  total_amount: number;
  status: string;
}

export default function ProjectDetailPage() {
  const params = useParams<{ id: string }>();
  const { activeOrgId } = useActiveOrg();
  const [project, setProject] = useState<ProjectView | null>(null);
  const [lines, setLines] = useState<ProductLine[]>([]);
  const [suppliers, setSuppliers] = useState<Participant[]>([]);
  const [rfqs, setRfqs] = useState<Rfq[]>([]);
  const [comparison, setComparison] = useState<ComparisonResponse | null>(null);
  const [pos, setPos] = useState<PurchaseOrder[]>([]);
  const [error, setError] = useState<string | null>(null);

  const [lineDesc, setLineDesc] = useState("");
  const [lineQty, setLineQty] = useState("1000");
  const [supplierOrgId, setSupplierOrgId] = useState("");
  const [rfqRef, setRfqRef] = useState("");
  const [poRef, setPoRef] = useState("");

  const loadAll = useCallback(async () => {
    if (!activeOrgId || !params.id) return;
    try {
      const token = await getAccessToken();
      const [p, l, s, r, c, o] = await Promise.all([
        apiFetch<ProjectView>(
          `/v1/organisations/${activeOrgId}/trade-projects/${params.id}`,
          { accessToken: token }
        ),
        apiFetch<ProductLine[]>(
          `/v1/organisations/${activeOrgId}/trade-projects/${params.id}/products`,
          { accessToken: token }
        ).catch(() => []),
        apiFetch<Participant[]>(
          `/v1/organisations/${activeOrgId}/trade-projects/${params.id}/suppliers`,
          { accessToken: token }
        ).catch(() => []),
        apiFetch<Rfq[]>(
          `/v1/organisations/${activeOrgId}/trade-projects/${params.id}/rfqs`,
          { accessToken: token }
        ).catch(() => []),
        apiFetch<ComparisonResponse>(
          `/v1/organisations/${activeOrgId}/trade-projects/${params.id}/quotation-comparison`,
          { accessToken: token }
        ).catch(() => null),
        apiFetch<PurchaseOrder[]>(
          `/v1/organisations/${activeOrgId}/trade-projects/${params.id}/purchase-orders`,
          { accessToken: token }
        ).catch(() => []),
      ]);
      setProject(p);
      setLines(l);
      setSuppliers(s);
      setRfqs(r);
      setComparison(c);
      setPos(o);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to load project");
    }
  }, [activeOrgId, params.id]);

  useEffect(() => {
    void loadAll();
  }, [loadAll]);

  async function handleAddLine(e: React.FormEvent) {
    e.preventDefault();
    if (!activeOrgId || !project) return;
    const token = await getAccessToken();
    await apiFetch(
      `/v1/organisations/${activeOrgId}/trade-projects/${project.id}/products`,
      {
        method: "POST",
        accessToken: token,
        body: JSON.stringify({
          description: lineDesc,
          quantity: Number(lineQty),
        }),
      }
    );
    setLineDesc("");
    await loadAll();
  }

  async function handleInviteSupplier(e: React.FormEvent) {
    e.preventDefault();
    if (!activeOrgId || !project) return;
    const token = await getAccessToken();
    await apiFetch(
      `/v1/organisations/${activeOrgId}/trade-projects/${project.id}/suppliers`,
      {
        method: "POST",
        accessToken: token,
        body: JSON.stringify({ supplier_organisation_id: supplierOrgId }),
      }
    );
    setSupplierOrgId("");
    await loadAll();
  }

  async function handleCreateRfq(e: React.FormEvent) {
    e.preventDefault();
    if (!activeOrgId || !project || suppliers.length === 0) return;
    const token = await getAccessToken();
    const created = await apiFetch<Rfq>(
      `/v1/organisations/${activeOrgId}/trade-projects/${project.id}/rfqs`,
      {
        method: "POST",
        accessToken: token,
        body: JSON.stringify({
          supplier_organisation_id: suppliers[0].organisation_id,
          rfq_reference: rfqRef,
        }),
      }
    );
    await apiFetch(
      `/v1/organisations/${activeOrgId}/rfqs/${created.id}/send`,
      { method: "POST", accessToken: token }
    );
    setRfqRef("");
    await loadAll();
  }

  async function handleAcceptQuote(quotationId: string) {
    if (!activeOrgId) return;
    const token = await getAccessToken();
    await apiFetch(
      `/v1/organisations/${activeOrgId}/quotations/${quotationId}/accept`,
      { method: "POST", accessToken: token }
    );
    await loadAll();
  }

  async function handleCreatePo(quotationId: string) {
    if (!activeOrgId || !project || !poRef.trim()) return;
    const token = await getAccessToken();
    await apiFetch(
      `/v1/organisations/${activeOrgId}/trade-projects/${project.id}/purchase-orders`,
      {
        method: "POST",
        accessToken: token,
        body: JSON.stringify({
          quotation_id: quotationId,
          reference_no: poRef,
        }),
      }
    );
    setPoRef("");
    await loadAll();
  }

  async function handleIssuePo(poId: string) {
    if (!activeOrgId) return;
    const token = await getAccessToken();
    await apiFetch(
      `/v1/organisations/${activeOrgId}/purchase-orders/${poId}/issue`,
      { method: "POST", accessToken: token }
    );
    await loadAll();
  }

  if (!project) {
    return <p className="text-sm text-slate-500">{error ?? "Loading project..."}</p>;
  }

  return (
    <div className="space-y-6">
      <div className="flex flex-wrap items-center justify-between gap-4">
        <div>
          <h1 className="text-2xl font-semibold text-slate-900">
            {project.title}
          </h1>
          <p className="text-xs text-slate-600">
            Ref: {project.project_reference ?? "—"} · {project.trade_direction} ·
            Dest: {project.destination_country ?? "—"} · Status: {project.status}
          </p>
        </div>
        <button
          type="button"
          onClick={() => window.print()}
          className="rounded border border-slate-300 px-3 py-1.5 text-xs font-medium"
        >
          Print Summary
        </button>
      </div>

      {/* Products & Requirements */}
      <div className="space-y-3 rounded-lg border border-slate-200 bg-white p-5">
        <h2 className="text-sm font-semibold text-slate-900">
          Products & Requirements
        </h2>
        <ul className="divide-y divide-slate-100 text-xs">
          {lines.map((l) => (
            <li key={l.id} className="flex justify-between py-2">
              <span>{l.description}</span>
              <span className="font-medium">
                {l.quantity} {l.unit}
              </span>
            </li>
          ))}
        </ul>
        <form onSubmit={handleAddLine} className="flex gap-2">
          <input
            required
            placeholder="Product description"
            value={lineDesc}
            onChange={(e) => setLineDesc(e.target.value)}
            className="flex-1 rounded border border-slate-300 px-3 py-1.5 text-xs"
          />
          <input
            type="number"
            required
            value={lineQty}
            onChange={(e) => setLineQty(e.target.value)}
            className="w-28 rounded border border-slate-300 px-3 py-1.5 text-xs"
          />
          <button
            type="submit"
            className="rounded bg-slate-900 px-3 py-1.5 text-xs font-medium text-white"
          >
            Add Line
          </button>
        </form>
      </div>

      {/* Suppliers & RFQs */}
      <div className="grid gap-4 sm:grid-cols-2">
        <div className="space-y-3 rounded-lg border border-slate-200 bg-white p-5">
          <h2 className="text-sm font-semibold text-slate-900">
            Invited Suppliers
          </h2>
          <ul className="divide-y divide-slate-100 text-xs">
            {suppliers.map((s) => (
              <li key={s.id} className="flex justify-between py-1.5">
                <span>{s.organisation_name || s.organisation_id}</span>
                <span className="rounded bg-slate-100 px-2 py-0.5">
                  {s.invitation_status}
                </span>
              </li>
            ))}
          </ul>
          <form onSubmit={handleInviteSupplier} className="flex gap-2">
            <input
              required
              placeholder="Supplier Organisation UUID"
              value={supplierOrgId}
              onChange={(e) => setSupplierOrgId(e.target.value)}
              className="flex-1 rounded border border-slate-300 px-2.5 py-1.5 text-xs"
            />
            <button
              type="submit"
              className="rounded bg-slate-900 px-3 py-1.5 text-xs font-medium text-white"
            >
              Invite
            </button>
          </form>
        </div>

        <div className="space-y-3 rounded-lg border border-slate-200 bg-white p-5">
          <h2 className="text-sm font-semibold text-slate-900">RFQs</h2>
          <ul className="divide-y divide-slate-100 text-xs">
            {rfqs.map((r) => (
              <li key={r.id} className="flex justify-between py-1.5">
                <span>{r.rfq_reference}</span>
                <span className="rounded bg-slate-100 px-2 py-0.5">
                  {r.status}
                </span>
              </li>
            ))}
          </ul>
          <form onSubmit={handleCreateRfq} className="flex gap-2">
            <input
              required
              placeholder="RFQ Reference (e.g. RFQ-001)"
              value={rfqRef}
              onChange={(e) => setRfqRef(e.target.value)}
              className="flex-1 rounded border border-slate-300 px-2.5 py-1.5 text-xs"
            />
            <button
              type="submit"
              className="rounded bg-slate-900 px-3 py-1.5 text-xs font-medium text-white"
            >
              Issue RFQ
            </button>
          </form>
        </div>
      </div>

      {/* Side-by-Side Quote Comparison */}
      <div className="space-y-3 rounded-lg border border-slate-200 bg-white p-5">
        <div className="flex items-center justify-between">
          <h2 className="text-sm font-semibold text-slate-900">
            Supplier Quote Comparison
          </h2>
          {comparison?.has_mixed_currencies && (
            <span className="rounded bg-amber-100 px-2 py-0.5 text-xs text-amber-800">
              Mixed currencies — do not compare totals directly
            </span>
          )}
        </div>
        {!comparison || comparison.rows.length === 0 ? (
          <p className="text-xs text-slate-500">
            No submitted quotations yet.
          </p>
        ) : (
          <table className="w-full text-left text-xs">
            <thead className="border-b border-slate-200 text-slate-500">
              <tr>
                <th className="py-2">Supplier</th>
                <th className="py-2">Total</th>
                <th className="py-2">Shipping</th>
                <th className="py-2">Lead Time</th>
                <th className="py-2">Status</th>
                <th className="py-2 text-right">Action</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-slate-100">
              {comparison.rows.map((q) => (
                <tr key={q.quotation_id}>
                  <td className="py-2 font-medium">
                    {q.supplier_name || q.quotation_reference}
                  </td>
                  <td className="py-2">
                    {q.total_amount} {q.currency}
                  </td>
                  <td className="py-2">
                    {q.shipping_estimate !== null
                      ? `${q.shipping_estimate} ${q.currency}`
                      : "Missing (not 0)"}
                  </td>
                  <td className="py-2">
                    {q.lead_time_days ? `${q.lead_time_days}d` : "—"}
                  </td>
                  <td className="py-2">{q.status}</td>
                  <td className="py-2 text-right space-x-2">
                    {q.status === "SUBMITTED" && (
                      <button
                        type="button"
                        onClick={() => handleAcceptQuote(q.quotation_id)}
                        className="rounded bg-emerald-700 px-2 py-1 text-white"
                      >
                        Accept
                      </button>
                    )}
                    {q.status === "ACCEPTED" && (
                      <span className="inline-flex gap-1">
                        <input
                          placeholder="PO #"
                          value={poRef}
                          onChange={(e) => setPoRef(e.target.value)}
                          className="w-20 rounded border border-slate-300 px-1.5 py-0.5"
                        />
                        <button
                          type="button"
                          onClick={() => handleCreatePo(q.quotation_id)}
                          className="rounded bg-slate-900 px-2 py-1 text-white"
                        >
                          Create PO
                        </button>
                      </span>
                    )}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </div>

      {/* Purchase Orders */}
      <div className="space-y-3 rounded-lg border border-slate-200 bg-white p-5">
        <h2 className="text-sm font-semibold text-slate-900">
          Purchase Orders
        </h2>
        {pos.length === 0 ? (
          <p className="text-xs text-slate-500">
            No Purchase Orders created yet.
          </p>
        ) : (
          <ul className="divide-y divide-slate-100 text-xs">
            {pos.map((po) => (
              <li key={po.id} className="flex items-center justify-between py-2">
                <span>
                  <strong>{po.reference_no}</strong> · {po.total_amount}{" "}
                  {po.currency} · {po.status}
                </span>
                {po.status === "DRAFT" && (
                  <button
                    type="button"
                    onClick={() => handleIssuePo(po.id)}
                    className="rounded bg-slate-900 px-2.5 py-1 text-white"
                  >
                    Issue PO
                  </button>
                )}
              </li>
            ))}
          </ul>
        )}
      </div>
    </div>
  );
}
