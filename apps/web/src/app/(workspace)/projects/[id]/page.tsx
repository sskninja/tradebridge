"use client";

import Link from "next/link";
import { useCallback, useEffect, useState } from "react";
import { useParams } from "next/navigation";
import { apiFetch } from "@/lib/api";
import { getAccessToken, useActiveOrg } from "@/lib/use-active-org";

interface ProjectView {
  id: string;
  owner_organisation_id: string;
  project_reference: string | null;
  title: string;
  trade_direction: string;
  destination_country: string | null;
  currency: string;
  status: string;
}

interface ProductLine {
  id: string;
  product_id: string | null;
  description: string;
  quantity: number;
  unit: string;
  target_unit_price: number | null;
  currency: string;
}

interface MasterProduct {
  id: string;
  sku: string | null;
  name: string;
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
  buyer_organisation_id: string;
  supplier_organisation_id: string;
  currency: string;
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
  buyer_organisation_id: string;
  supplier_organisation_id: string;
  currency: string;
  total_amount: number;
  status: string;
}

interface LinkedShipment {
  id: string;
  shipment_reference: string;
  project_id: string | null;
  status: string;
  origin_country: string | null;
  destination_country: string | null;
}

interface LinkedDocument {
  id: string;
  project_id: string | null;
  category: string;
  filename: string;
  verification_status: string;
}

interface LinkedTask {
  id: string;
  title: string;
  status: string;
  priority: string;
  related_entity_type: string | null;
  related_entity_id: string | null;
}

export default function ProjectDetailPage() {
  const params = useParams<{ id: string }>();
  const { activeOrgId } = useActiveOrg();
  const [project, setProject] = useState<ProjectView | null>(null);
  const [lines, setLines] = useState<ProductLine[]>([]);
  const [masterProducts, setMasterProducts] = useState<MasterProduct[]>([]);
  const [suppliers, setSuppliers] = useState<Participant[]>([]);
  const [rfqs, setRfqs] = useState<Rfq[]>([]);
  const [comparison, setComparison] = useState<ComparisonResponse | null>(null);
  const [pos, setPos] = useState<PurchaseOrder[]>([]);
  const [shipments, setShipments] = useState<LinkedShipment[]>([]);
  const [documents, setDocuments] = useState<LinkedDocument[]>([]);
  const [tasks, setTasks] = useState<LinkedTask[]>([]);
  const [error, setError] = useState<string | null>(null);
  const [actionMsg, setActionMsg] = useState<string | null>(null);

  const [selectedProductId, setSelectedProductId] = useState("");
  const [lineDesc, setLineDesc] = useState("");
  const [lineQty, setLineQty] = useState("1000");
  const [supplierOrgId, setSupplierOrgId] = useState("");
  const [rfqSupplierId, setRfqSupplierId] = useState("");
  const [rfqRef, setRfqRef] = useState("");
  const [poRef, setPoRef] = useState("");

  // Supplier quotation submission state
  const [quoteRfqId, setQuoteRfqId] = useState<string | null>(null);
  const [quoteRef, setQuoteRef] = useState("");
  const [quoteUnitPrice, setQuoteUnitPrice] = useState("10");
  const [quoteShipping, setQuoteShipping] = useState("");
  const [quoteLeadDays, setQuoteLeadDays] = useState("30");

  const loadAll = useCallback(async () => {
    if (!activeOrgId || !params.id) return;
    try {
      setError(null);
      const token = await getAccessToken();
      const [p, l, s, r, c, o, mp, sh, doc, tsk] = await Promise.all([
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
        apiFetch<MasterProduct[]>(
          `/v1/organisations/${activeOrgId}/products`,
          { accessToken: token }
        ).catch(() => []),
        apiFetch<LinkedShipment[]>(
          `/v1/organisations/${activeOrgId}/shipments`,
          { accessToken: token }
        ).catch(() => []),
        apiFetch<LinkedDocument[]>(
          `/v1/organisations/${activeOrgId}/documents`,
          { accessToken: token }
        ).catch(() => []),
        apiFetch<LinkedTask[]>(
          `/v1/organisations/${activeOrgId}/tasks`,
          { accessToken: token }
        ).catch(() => []),
      ]);
      setProject(p);
      setLines(l);
      setSuppliers(s);
      if (s.length > 0 && !rfqSupplierId) {
        setRfqSupplierId(s[0].organisation_id);
      }
      setRfqs(r);
      setComparison(c);
      setPos(o);
      setMasterProducts(mp);
      setShipments(sh.filter((item) => item.project_id === params.id));
      setDocuments(doc.filter((item) => item.project_id === params.id));
      setTasks(
        tsk.filter(
          (item) =>
            item.related_entity_type === "TRADE_PROJECT" &&
            item.related_entity_id === params.id
        )
      );
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to load project");
    }
  }, [activeOrgId, params.id, rfqSupplierId]);

  useEffect(() => {
    void loadAll();
  }, [loadAll]);

  const isBuyer = Boolean(project && activeOrgId === project.owner_organisation_id);

  async function handleAddLine(e: React.FormEvent) {
    e.preventDefault();
    if (!activeOrgId || !project) return;
    setActionMsg(null);
    const token = await getAccessToken();
    await apiFetch(
      `/v1/organisations/${activeOrgId}/trade-projects/${project.id}/products`,
      {
        method: "POST",
        accessToken: token,
        body: JSON.stringify({
          product_id: selectedProductId || null,
          description: lineDesc,
          quantity: Number(lineQty),
        }),
      }
    );
    setSelectedProductId("");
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

  async function handleRespondInvite(invitationId: string, decision: "accept" | "decline") {
    if (!activeOrgId) return;
    const token = await getAccessToken();
    await apiFetch(
      `/v1/organisations/${activeOrgId}/supplier-invitations/${invitationId}/${decision}`,
      { method: "POST", accessToken: token }
    );
    setActionMsg(`Invitation ${decision}ed.`);
    await loadAll();
  }

  async function handleCreateRfq(e: React.FormEvent) {
    e.preventDefault();
    if (!activeOrgId || !project) return;
    const targetSupplier = rfqSupplierId || suppliers[0]?.organisation_id;
    if (!targetSupplier) return;
    const token = await getAccessToken();
    const created = await apiFetch<Rfq>(
      `/v1/organisations/${activeOrgId}/trade-projects/${project.id}/rfqs`,
      {
        method: "POST",
        accessToken: token,
        body: JSON.stringify({
          supplier_organisation_id: targetSupplier,
          rfq_reference: rfqRef,
        }),
      }
    );
    await apiFetch(
      `/v1/organisations/${activeOrgId}/rfqs/${created.id}/send`,
      { method: "POST", accessToken: token }
    );
    setRfqRef("");
    setActionMsg(`RFQ ${created.rfq_reference} issued to supplier.`);
    await loadAll();
  }

  async function handleSubmitSupplierQuote(e: React.FormEvent) {
    e.preventDefault();
    if (!activeOrgId || !quoteRfqId) return;
    const token = await getAccessToken();
    const quoteLines =
      lines.length > 0
        ? lines.map((l) => ({
            project_product_id: l.id,
            description: l.description,
            quantity: l.quantity,
            unit_price: Number(quoteUnitPrice),
          }))
        : [
            {
              description: "Quoted project lot",
              quantity: 1,
              unit_price: Number(quoteUnitPrice),
            },
          ];

    const created = await apiFetch<{ id: string }>(
      `/v1/organisations/${activeOrgId}/rfqs/${quoteRfqId}/quotations`,
      {
        method: "POST",
        accessToken: token,
        body: JSON.stringify({
          quotation_reference: quoteRef,
          currency: project?.currency ?? "EUR",
          lead_time_days: Number(quoteLeadDays) || null,
          shipping_estimate: quoteShipping ? Number(quoteShipping) : null,
          lines: quoteLines,
        }),
      }
    );
    await apiFetch(
      `/v1/organisations/${activeOrgId}/quotations/${created.id}/submit`,
      { method: "POST", accessToken: token }
    );
    setQuoteRfqId(null);
    setQuoteRef("");
    setActionMsg("Quotation submitted to buyer.");
    await loadAll();
  }

  async function handleQuoteDecision(
    quotationId: string,
    decision: "accept" | "reject"
  ) {
    if (!activeOrgId) return;
    const token = await getAccessToken();
    await apiFetch(
      `/v1/organisations/${activeOrgId}/quotations/${quotationId}/${decision}`,
      { method: "POST", accessToken: token }
    );
    setActionMsg(`Quotation ${decision}ed.`);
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
    setActionMsg("Draft Purchase Order created.");
    await loadAll();
  }

  async function handlePoAction(poId: string, action: "issue" | "acknowledge") {
    if (!activeOrgId) return;
    const token = await getAccessToken();
    await apiFetch(
      `/v1/organisations/${activeOrgId}/purchase-orders/${poId}/${action}`,
      { method: "POST", accessToken: token }
    );
    setActionMsg(`Purchase Order ${action}d.`);
    await loadAll();
  }

  if (!project) {
    return (
      <p className="text-sm text-slate-500 dark:text-slate-400">
        {error ?? "Loading project..."}
      </p>
    );
  }

  return (
    <div className="space-y-6">
      <div className="flex flex-wrap items-center justify-between gap-4">
        <div>
          <div className="flex items-center gap-2">
            <h1 className="text-2xl font-semibold text-slate-900 dark:text-slate-100">
              {project.title}
            </h1>
            <span className="rounded bg-slate-100 px-2 py-0.5 text-xs font-medium text-slate-700 dark:bg-slate-800 dark:text-slate-300">
              {isBuyer ? "Buyer View" : "Supplier View"}
            </span>
          </div>
          <p className="text-xs text-slate-600 dark:text-slate-400">
            Ref: {project.project_reference ?? "—"} · {project.trade_direction} ·
            Dest: {project.destination_country ?? "—"} · Currency:{" "}
            {project.currency} · Status: {project.status}
          </p>
        </div>
        <div className="flex flex-wrap gap-2">
          <Link
            href="/trade-intelligence"
            className="rounded border border-slate-300 px-3 py-1.5 text-xs font-medium text-slate-700 hover:bg-slate-50 dark:border-slate-700 dark:text-slate-200 dark:hover:bg-slate-800"
          >
            Landed Cost & Tariffs
          </Link>
          <Link
            href="/shipments"
            className="rounded border border-slate-300 px-3 py-1.5 text-xs font-medium text-slate-700 hover:bg-slate-50 dark:border-slate-700 dark:text-slate-200 dark:hover:bg-slate-800"
          >
            Shipments ({shipments.length})
          </Link>
          <button
            type="button"
            onClick={() => window.print()}
            className="rounded border border-slate-300 px-3 py-1.5 text-xs font-medium text-slate-700 hover:bg-slate-50 dark:border-slate-700 dark:text-slate-200 dark:hover:bg-slate-800"
          >
            Print Summary
          </button>
        </div>
      </div>

      {actionMsg && (
        <div className="rounded-md border border-emerald-200 bg-emerald-50 px-3 py-2 text-xs text-emerald-800 dark:border-emerald-900 dark:bg-emerald-950/40 dark:text-emerald-300">
          {actionMsg}
        </div>
      )}

      {/* Products & Requirements */}
      <div className="space-y-3 rounded-lg border border-slate-200 bg-white p-5 dark:border-slate-800 dark:bg-slate-900">
        <div className="flex items-center justify-between">
          <h2 className="text-sm font-semibold text-slate-900 dark:text-slate-100">
            Products & Requirements
          </h2>
          <Link
            href="/products"
            className="text-xs font-medium text-slate-600 hover:underline dark:text-slate-300"
          >
            Open Product Master →
          </Link>
        </div>
        {lines.length === 0 ? (
          <p className="text-xs text-slate-500 dark:text-slate-400">
            No product lines added yet.
          </p>
        ) : (
          <ul className="divide-y divide-slate-100 text-xs dark:divide-slate-800">
            {lines.map((l) => (
              <li
                key={l.id}
                className="flex flex-wrap items-center justify-between gap-2 py-2"
              >
                <div className="space-y-0.5">
                  <span className="font-medium text-slate-900 dark:text-slate-100">
                    {l.description}
                  </span>
                  {l.product_id && (
                    <div className="flex gap-3 text-[11px] text-slate-500 dark:text-slate-400">
                      <Link
                        href={`/products/${l.product_id}`}
                        className="hover:underline"
                      >
                        Product Spec
                      </Link>
                      <Link
                        href={`/products/${l.product_id}/origin`}
                        className="hover:underline"
                      >
                        Origin Readiness
                      </Link>
                      <Link
                        href={`/products/${l.product_id}/compliance`}
                        className="hover:underline"
                      >
                        EU Compliance
                      </Link>
                    </div>
                  )}
                </div>
                <span className="font-medium text-slate-700 dark:text-slate-200">
                  {l.quantity} {l.unit}
                </span>
              </li>
            ))}
          </ul>
        )}

        {isBuyer && (
          <form onSubmit={handleAddLine} className="flex flex-wrap gap-2 pt-1">
            <select
              value={selectedProductId}
              onChange={(e) => {
                const pid = e.target.value;
                setSelectedProductId(pid);
                const found = masterProducts.find((m) => m.id === pid);
                if (found && !lineDesc) {
                  setLineDesc(found.name);
                }
              }}
              className="rounded border border-slate-300 bg-white px-2.5 py-1.5 text-xs dark:border-slate-700 dark:bg-slate-950 dark:text-slate-100"
            >
              <option value="">Link Product Master (optional)</option>
              {masterProducts.map((m) => (
                <option key={m.id} value={m.id}>
                  {m.sku ? `${m.sku} — ` : ""}
                  {m.name}
                </option>
              ))}
            </select>
            <input
              required
              placeholder="Product description"
              value={lineDesc}
              onChange={(e) => setLineDesc(e.target.value)}
              className="min-w-[180px] flex-1 rounded border border-slate-300 bg-white px-3 py-1.5 text-xs dark:border-slate-700 dark:bg-slate-950 dark:text-slate-100"
            />
            <input
              type="number"
              required
              value={lineQty}
              onChange={(e) => setLineQty(e.target.value)}
              className="w-28 rounded border border-slate-300 bg-white px-3 py-1.5 text-xs dark:border-slate-700 dark:bg-slate-950 dark:text-slate-100"
            />
            <button
              type="submit"
              className="rounded bg-slate-900 px-3 py-1.5 text-xs font-medium text-white dark:bg-slate-100 dark:text-slate-900"
            >
              Add Line
            </button>
          </form>
        )}
      </div>

      {/* Suppliers & RFQs */}
      <div className="grid gap-4 sm:grid-cols-2">
        <div className="space-y-3 rounded-lg border border-slate-200 bg-white p-5 dark:border-slate-800 dark:bg-slate-900">
          <h2 className="text-sm font-semibold text-slate-900 dark:text-slate-100">
            Invited Suppliers
          </h2>
          <ul className="divide-y divide-slate-100 text-xs dark:divide-slate-800">
            {suppliers.map((s) => (
              <li
                key={s.id}
                className="flex items-center justify-between gap-2 py-1.5"
              >
                <span className="text-slate-800 dark:text-slate-200">
                  {s.organisation_name || s.organisation_id}
                </span>
                <div className="flex items-center gap-2">
                  <span className="rounded bg-slate-100 px-2 py-0.5 text-slate-700 dark:bg-slate-800 dark:text-slate-300">
                    {s.invitation_status}
                  </span>
                  {s.organisation_id === activeOrgId &&
                    s.invitation_status === "INVITED" && (
                      <>
                        <button
                          type="button"
                          onClick={() => handleRespondInvite(s.id, "accept")}
                          className="rounded bg-emerald-700 px-2 py-0.5 text-white"
                        >
                          Accept
                        </button>
                        <button
                          type="button"
                          onClick={() => handleRespondInvite(s.id, "decline")}
                          className="rounded bg-rose-700 px-2 py-0.5 text-white"
                        >
                          Decline
                        </button>
                      </>
                    )}
                </div>
              </li>
            ))}
          </ul>
          {isBuyer && (
            <form onSubmit={handleInviteSupplier} className="flex gap-2">
              <input
                required
                placeholder="Supplier Organisation UUID"
                value={supplierOrgId}
                onChange={(e) => setSupplierOrgId(e.target.value)}
                className="flex-1 rounded border border-slate-300 bg-white px-2.5 py-1.5 text-xs dark:border-slate-700 dark:bg-slate-950 dark:text-slate-100"
              />
              <button
                type="submit"
                className="rounded bg-slate-900 px-3 py-1.5 text-xs font-medium text-white dark:bg-slate-100 dark:text-slate-900"
              >
                Invite
              </button>
            </form>
          )}
        </div>

        <div className="space-y-3 rounded-lg border border-slate-200 bg-white p-5 dark:border-slate-800 dark:bg-slate-900">
          <h2 className="text-sm font-semibold text-slate-900 dark:text-slate-100">
            RFQs
          </h2>
          <ul className="divide-y divide-slate-100 text-xs dark:divide-slate-800">
            {rfqs.map((r) => (
              <li
                key={r.id}
                className="flex items-center justify-between gap-2 py-1.5"
              >
                <span className="text-slate-800 dark:text-slate-200">
                  {r.rfq_reference}
                </span>
                <div className="flex items-center gap-2">
                  <span className="rounded bg-slate-100 px-2 py-0.5 text-slate-700 dark:bg-slate-800 dark:text-slate-300">
                    {r.status}
                  </span>
                  {r.supplier_organisation_id === activeOrgId &&
                    r.status !== "DRAFT" && (
                      <button
                        type="button"
                        onClick={() => {
                          setQuoteRfqId(r.id);
                          setQuoteRef(`Q-${r.rfq_reference}`);
                        }}
                        className="rounded bg-slate-900 px-2 py-0.5 text-white dark:bg-slate-100 dark:text-slate-900"
                      >
                        Submit Quote
                      </button>
                    )}
                </div>
              </li>
            ))}
          </ul>

          {isBuyer && (
            <form onSubmit={handleCreateRfq} className="flex flex-wrap gap-2">
              {suppliers.length > 1 && (
                <select
                  value={rfqSupplierId}
                  onChange={(e) => setRfqSupplierId(e.target.value)}
                  className="rounded border border-slate-300 bg-white px-2 py-1.5 text-xs dark:border-slate-700 dark:bg-slate-950 dark:text-slate-100"
                >
                  {suppliers.map((s) => (
                    <option key={s.organisation_id} value={s.organisation_id}>
                      {s.organisation_name || s.organisation_id}
                    </option>
                  ))}
                </select>
              )}
              <input
                required
                placeholder="RFQ Reference (e.g. RFQ-001)"
                value={rfqRef}
                onChange={(e) => setRfqRef(e.target.value)}
                className="flex-1 rounded border border-slate-300 bg-white px-2.5 py-1.5 text-xs dark:border-slate-700 dark:bg-slate-950 dark:text-slate-100"
              />
              <button
                type="submit"
                className="rounded bg-slate-900 px-3 py-1.5 text-xs font-medium text-white dark:bg-slate-100 dark:text-slate-900"
              >
                Issue RFQ
              </button>
            </form>
          )}

          {quoteRfqId && (
            <form
              onSubmit={handleSubmitSupplierQuote}
              className="space-y-2 rounded border border-slate-200 bg-slate-50 p-3 text-xs dark:border-slate-700 dark:bg-slate-950"
            >
              <div className="font-semibold text-slate-800 dark:text-slate-200">
                Submit Supplier Quotation
              </div>
              <div className="grid grid-cols-2 gap-2">
                <input
                  required
                  placeholder="Quote Ref"
                  value={quoteRef}
                  onChange={(e) => setQuoteRef(e.target.value)}
                  className="rounded border border-slate-300 bg-white px-2 py-1 dark:border-slate-700 dark:bg-slate-900"
                />
                <input
                  required
                  type="number"
                  step="0.01"
                  placeholder="Unit Price"
                  value={quoteUnitPrice}
                  onChange={(e) => setQuoteUnitPrice(e.target.value)}
                  className="rounded border border-slate-300 bg-white px-2 py-1 dark:border-slate-700 dark:bg-slate-900"
                />
                <input
                  type="number"
                  step="0.01"
                  placeholder="Shipping Estimate (optional)"
                  value={quoteShipping}
                  onChange={(e) => setQuoteShipping(e.target.value)}
                  className="rounded border border-slate-300 bg-white px-2 py-1 dark:border-slate-700 dark:bg-slate-900"
                />
                <input
                  type="number"
                  placeholder="Lead Time Days"
                  value={quoteLeadDays}
                  onChange={(e) => setQuoteLeadDays(e.target.value)}
                  className="rounded border border-slate-300 bg-white px-2 py-1 dark:border-slate-700 dark:bg-slate-900"
                />
              </div>
              <div className="flex gap-2">
                <button
                  type="submit"
                  className="rounded bg-emerald-700 px-3 py-1 font-medium text-white"
                >
                  Submit Quotation
                </button>
                <button
                  type="button"
                  onClick={() => setQuoteRfqId(null)}
                  className="rounded border border-slate-300 px-3 py-1 dark:border-slate-700"
                >
                  Cancel
                </button>
              </div>
            </form>
          )}
        </div>
      </div>

      {/* Side-by-Side Quote Comparison */}
      <div className="space-y-3 rounded-lg border border-slate-200 bg-white p-5 dark:border-slate-800 dark:bg-slate-900">
        <div className="flex items-center justify-between">
          <h2 className="text-sm font-semibold text-slate-900 dark:text-slate-100">
            Supplier Quote Comparison
          </h2>
          {comparison?.has_mixed_currencies && (
            <span className="rounded bg-amber-100 px-2 py-0.5 text-xs text-amber-800 dark:bg-amber-950 dark:text-amber-300">
              Mixed currencies — do not compare totals directly
            </span>
          )}
        </div>
        {!comparison || comparison.rows.length === 0 ? (
          <p className="text-xs text-slate-500 dark:text-slate-400">
            No submitted quotations yet.
          </p>
        ) : (
          <div className="overflow-x-auto">
            <table className="w-full text-left text-xs">
              <thead className="border-b border-slate-200 text-slate-500 dark:border-slate-800 dark:text-slate-400">
                <tr>
                  <th className="py-2">Supplier</th>
                  <th className="py-2">Total</th>
                  <th className="py-2">Shipping</th>
                  <th className="py-2">Lead Time</th>
                  <th className="py-2">Status</th>
                  <th className="py-2 text-right">Action</th>
                </tr>
              </thead>
              <tbody className="divide-y divide-slate-100 dark:divide-slate-800">
                {comparison.rows.map((q) => (
                  <tr key={q.quotation_id}>
                    <td className="py-2 font-medium text-slate-900 dark:text-slate-100">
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
                    <td className="space-x-2 py-2 text-right">
                      {isBuyer && q.status === "SUBMITTED" && (
                        <>
                          <button
                            type="button"
                            onClick={() =>
                              handleQuoteDecision(q.quotation_id, "accept")
                            }
                            className="rounded bg-emerald-700 px-2 py-1 text-white"
                          >
                            Accept
                          </button>
                          <button
                            type="button"
                            onClick={() =>
                              handleQuoteDecision(q.quotation_id, "reject")
                            }
                            className="rounded bg-rose-700 px-2 py-1 text-white"
                          >
                            Reject
                          </button>
                        </>
                      )}
                      {isBuyer && q.status === "ACCEPTED" && (
                        <span className="inline-flex gap-1">
                          <input
                            placeholder="PO #"
                            value={poRef}
                            onChange={(e) => setPoRef(e.target.value)}
                            className="w-20 rounded border border-slate-300 bg-white px-1.5 py-0.5 dark:border-slate-700 dark:bg-slate-950"
                          />
                          <button
                            type="button"
                            onClick={() => handleCreatePo(q.quotation_id)}
                            className="rounded bg-slate-900 px-2 py-1 text-white dark:bg-slate-100 dark:text-slate-900"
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
          </div>
        )}
      </div>

      {/* Purchase Orders */}
      <div className="space-y-3 rounded-lg border border-slate-200 bg-white p-5 dark:border-slate-800 dark:bg-slate-900">
        <h2 className="text-sm font-semibold text-slate-900 dark:text-slate-100">
          Purchase Orders
        </h2>
        {pos.length === 0 ? (
          <p className="text-xs text-slate-500 dark:text-slate-400">
            No Purchase Orders created yet.
          </p>
        ) : (
          <ul className="divide-y divide-slate-100 text-xs dark:divide-slate-800">
            {pos.map((po) => (
              <li
                key={po.id}
                className="flex items-center justify-between py-2"
              >
                <span>
                  <strong>{po.reference_no}</strong> · {po.total_amount}{" "}
                  {po.currency} · {po.status}
                </span>
                <div className="flex gap-2">
                  {po.status === "DRAFT" &&
                    po.buyer_organisation_id === activeOrgId && (
                      <button
                        type="button"
                        onClick={() => handlePoAction(po.id, "issue")}
                        className="rounded bg-slate-900 px-2.5 py-1 text-white dark:bg-slate-100 dark:text-slate-900"
                      >
                        Issue PO
                      </button>
                    )}
                  {po.status === "ISSUED" &&
                    po.supplier_organisation_id === activeOrgId && (
                      <button
                        type="button"
                        onClick={() => handlePoAction(po.id, "acknowledge")}
                        className="rounded bg-emerald-700 px-2.5 py-1 text-white"
                      >
                        Acknowledge PO
                      </button>
                    )}
                </div>
              </li>
            ))}
          </ul>
        )}
      </div>

      {/* Linked Shipments, Documents, and Tasks */}
      <div className="grid gap-4 md:grid-cols-3">
        <div className="space-y-2 rounded-lg border border-slate-200 bg-white p-4 dark:border-slate-800 dark:bg-slate-900">
          <div className="flex items-center justify-between">
            <h3 className="text-xs font-semibold uppercase tracking-wide text-slate-700 dark:text-slate-300">
              Shipments
            </h3>
            <Link
              href="/shipments"
              className="text-xs text-slate-600 hover:underline dark:text-slate-400"
            >
              View all
            </Link>
          </div>
          {shipments.length === 0 ? (
            <p className="text-xs text-slate-500 dark:text-slate-400">
              No shipments linked yet.
            </p>
          ) : (
            <ul className="space-y-1 text-xs">
              {shipments.map((s) => (
                <li key={s.id} className="flex justify-between">
                  <Link
                    href={`/shipments/${s.id}`}
                    className="font-medium hover:underline"
                  >
                    {s.shipment_reference}
                  </Link>
                  <span className="text-slate-500">{s.status}</span>
                </li>
              ))}
            </ul>
          )}
        </div>

        <div className="space-y-2 rounded-lg border border-slate-200 bg-white p-4 dark:border-slate-800 dark:bg-slate-900">
          <div className="flex items-center justify-between">
            <h3 className="text-xs font-semibold uppercase tracking-wide text-slate-700 dark:text-slate-300">
              Documents
            </h3>
            <Link
              href="/documents"
              className="text-xs text-slate-600 hover:underline dark:text-slate-400"
            >
              Vault
            </Link>
          </div>
          {documents.length === 0 ? (
            <p className="text-xs text-slate-500 dark:text-slate-400">
              No project documents yet.
            </p>
          ) : (
            <ul className="space-y-1 text-xs">
              {documents.map((d) => (
                <li key={d.id} className="flex justify-between">
                  <Link
                    href={`/documents/${d.id}`}
                    className="truncate font-medium hover:underline"
                  >
                    {d.filename}
                  </Link>
                  <span className="text-slate-500">
                    {d.verification_status}
                  </span>
                </li>
              ))}
            </ul>
          )}
        </div>

        <div className="space-y-2 rounded-lg border border-slate-200 bg-white p-4 dark:border-slate-800 dark:bg-slate-900">
          <div className="flex items-center justify-between">
            <h3 className="text-xs font-semibold uppercase tracking-wide text-slate-700 dark:text-slate-300">
              Tasks
            </h3>
            <Link
              href="/tasks"
              className="text-xs text-slate-600 hover:underline dark:text-slate-400"
            >
              Open tasks
            </Link>
          </div>
          {tasks.length === 0 ? (
            <p className="text-xs text-slate-500 dark:text-slate-400">
              No project tasks yet.
            </p>
          ) : (
            <ul className="space-y-1 text-xs">
              {tasks.map((t) => (
                <li key={t.id} className="flex justify-between">
                  <span className="truncate font-medium">{t.title}</span>
                  <span className="text-slate-500">{t.status}</span>
                </li>
              ))}
            </ul>
          )}
        </div>
      </div>
    </div>
  );
}
