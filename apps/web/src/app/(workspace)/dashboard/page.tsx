"use client";

import { useCallback, useEffect, useState } from "react";
import Link from "next/link";
import { apiFetch } from "@/lib/api";
import { getAccessToken, useActiveOrg } from "@/lib/use-active-org";

interface Overview {
  active_projects: number;
  open_rfqs: number;
  submitted_quotations: number;
  issued_purchase_orders: number;
  active_shipments: number;
  delivered_shipments: number;
  open_shipment_exceptions: number;
  open_tasks: number;
  pending_document_reviews: number;
  origin_reviews_required: number;
  compliance_reviews_required: number;
  po_totals_by_currency: Array<{
    currency: string;
    count: number;
    total_amount: number;
  }>;
}

export default function DashboardPage() {
  const { activeOrgId } = useActiveOrg();
  const [data, setData] = useState<Overview | null>(null);

  const loadOverview = useCallback(async () => {
    if (!activeOrgId) return;
    try {
      const token = await getAccessToken();
      const res = await apiFetch<Overview>(
        `/v1/organisations/${activeOrgId}/analytics/overview`,
        { accessToken: token }
      );
      setData(res);
    } catch {
      // keep clean empty state if backend not connected
    }
  }, [activeOrgId]);

  useEffect(() => {
    void loadOverview();
  }, [loadOverview]);

  const tradeCards = [
    { label: "Active Trade Projects", value: data?.active_projects ?? 0, href: "/projects" },
    { label: "Open RFQs", value: data?.open_rfqs ?? 0, href: "/projects" },
    { label: "Active Shipments", value: data?.active_shipments ?? 0, href: "/shipments" },
    { label: "Open Tasks", value: data?.open_tasks ?? 0, href: "/tasks" },
  ];

  const actionCards = [
    { label: "Open Shipment Exceptions", value: data?.open_shipment_exceptions ?? 0, href: "/shipments" },
    { label: "Pending Document Reviews", value: data?.pending_document_reviews ?? 0, href: "/documents" },
    { label: "Origin Reviews Required", value: data?.origin_reviews_required ?? 0, href: "/products" },
    { label: "Compliance Reviews Required", value: data?.compliance_reviews_required ?? 0, href: "/products" },
  ];

  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-2xl font-semibold text-slate-900">Dashboard</h1>
          <p className="text-sm text-slate-600">
            Operational overview of India–EU trade projects, shipments, and compliance readiness.
          </p>
        </div>
        <div className="flex gap-2">
          <Link
            href="/reports"
            className="rounded-md border border-slate-300 px-3.5 py-2 text-sm font-medium hover:bg-slate-100"
          >
            Reports & CSV
          </Link>
          <Link
            href="/projects"
            className="rounded-md bg-slate-900 px-3.5 py-2 text-sm font-medium text-white hover:bg-slate-800"
          >
            New Trade Project
          </Link>
        </div>
      </div>

      <section className="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
        {tradeCards.map((card) => (
          <Link
            key={card.label}
            href={card.href}
            className="rounded-lg border border-slate-200 bg-white p-4 hover:border-slate-300"
          >
            <p className="text-xs font-medium text-slate-500">{card.label}</p>
            <p className="mt-2 text-2xl font-semibold text-slate-900">
              {card.value}
            </p>
          </Link>
        ))}
      </section>

      <section className="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
        {actionCards.map((card) => (
          <Link
            key={card.label}
            href={card.href}
            className="rounded-lg border border-slate-200 bg-white p-4 hover:border-slate-300"
          >
            <p className="text-xs font-medium text-slate-500">{card.label}</p>
            <p className="mt-2 text-2xl font-semibold text-slate-900">
              {card.value}
            </p>
          </Link>
        ))}
      </section>

      <section className="rounded-lg border border-slate-200 bg-white p-5">
        <h2 className="text-sm font-semibold text-slate-900">
          Purchase Order Totals (Grouped by Currency)
        </h2>
        {!data || data.po_totals_by_currency.length === 0 ? (
          <p className="mt-2 text-sm text-slate-500">
            No Purchase Orders recorded yet. Currencies are never combined without verified conversion.
          </p>
        ) : (
          <div className="mt-3 grid gap-3 sm:grid-cols-3">
            {data.po_totals_by_currency.map((c) => (
              <div key={c.currency} className="rounded border border-slate-200 p-3 text-sm">
                <span className="text-xs text-slate-500">{c.currency} ({c.count} POs)</span>
                <p className="font-semibold text-slate-900">
                  {c.total_amount.toLocaleString()} {c.currency}
                </p>
              </div>
            ))}
          </div>
        )}
      </section>
    </div>
  );
}
