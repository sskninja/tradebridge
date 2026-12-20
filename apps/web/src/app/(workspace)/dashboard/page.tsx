"use client";

import { useCallback, useEffect, useState } from "react";
import Link from "next/link";
import { ArrowRight, Briefcase, FileText, Package, Plus } from "lucide-react";
import { apiFetch } from "@/lib/api";
import { getAccessToken, useActiveOrg } from "@/lib/use-active-org";
import { PageHeader } from "@/components/patterns/page-header";
import { EmptyState } from "@/components/patterns/empty-state";
import { LoadingState } from "@/components/patterns/loading-state";
import { Button } from "@/components/ui/button";
import {
  Card,
  CardContent,
  CardDescription,
  CardHeader,
  CardTitle,
} from "@/components/ui/card";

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
  const { activeOrgId, orgs } = useActiveOrg();
  const [data, setData] = useState<Overview | null>(null);
  const [loading, setLoading] = useState(false);

  const activeOrg = orgs.find((o) => o.id === activeOrgId);

  const loadOverview = useCallback(async () => {
    if (!activeOrgId) return;
    setLoading(true);
    try {
      const token = await getAccessToken();
      const res = await apiFetch<Overview>(
        `/v1/organisations/${activeOrgId}/analytics/overview`,
        { accessToken: token }
      );
      setData(res);
    } catch {
      setData(null);
    } finally {
      setLoading(false);
    }
  }, [activeOrgId]);

  useEffect(() => {
    void loadOverview();
  }, [loadOverview]);

  if (!activeOrgId) {
    return (
      <div className="space-y-6">
        <PageHeader
          title="Welcome to TradeBridge"
          description="Set up your exporter or importer organisation to start managing India–EU trade workflows."
        />
        <EmptyState
          title="No active organisation selected"
          description="Create your company workspace or accept an invitation to begin."
          action={
            <Link href="/onboarding">
              <Button>
                <Plus className="h-4 w-4" />
                Set up organisation
              </Button>
            </Link>
          }
        />
      </div>
    );
  }

  const kpis = [
    {
      label: "Active Trade Projects",
      value: data?.active_projects ?? 0,
      href: "/projects",
    },
    {
      label: "Open RFQs",
      value: data?.open_rfqs ?? 0,
      href: "/projects",
    },
    {
      label: "Quotations Submitted",
      value: data?.submitted_quotations ?? 0,
      href: "/projects",
    },
    {
      label: "Issued Purchase Orders",
      value: data?.issued_purchase_orders ?? 0,
      href: "/projects",
    },
    {
      label: "Shipments in Progress",
      value: data?.active_shipments ?? 0,
      href: "/shipments",
    },
  ];

  const attentionItems = [
    {
      label: "Open Tasks",
      count: data?.open_tasks ?? 0,
      href: "/tasks",
    },
    {
      label: "Pending Document Reviews",
      count: data?.pending_document_reviews ?? 0,
      href: "/documents",
    },
    {
      label: "Origin Assessments Needing Review",
      count: data?.origin_reviews_required ?? 0,
      href: "/products",
    },
    {
      label: "Compliance Reviews Required",
      count: data?.compliance_reviews_required ?? 0,
      href: "/products",
    },
    {
      label: "Open Shipment Exceptions",
      count: data?.open_shipment_exceptions ?? 0,
      href: "/shipments",
    },
  ];

  return (
    <div className="space-y-6">
      <PageHeader
        title={activeOrg ? `${activeOrg.name}` : "Workspace Overview"}
        description="Operational summary of trade projects, RFQs, compliance reviews, and active shipments."
        actions={
          <>
            <Link href="/reports">
              <Button variant="outline" size="sm">
                Reports & CSV
              </Button>
            </Link>
            <Link href="/projects">
              <Button size="sm">
                <Plus className="h-4 w-4" />
                New Trade Project
              </Button>
            </Link>
          </>
        }
      />

      {loading && !data ? (
        <LoadingState rows={4} />
      ) : (
        <>
          {/* Restrained 5-column KPI row */}
          <section className="grid gap-3 sm:grid-cols-2 lg:grid-cols-5">
            {kpis.map((kpi) => (
              <Link key={kpi.label} href={kpi.href}>
                <Card className="transition-colors hover:border-slate-400 dark:hover:border-slate-600">
                  <CardContent className="p-4">
                    <p className="text-xs font-medium text-[var(--muted-foreground)]">
                      {kpi.label}
                    </p>
                    <p className="mt-2 text-2xl font-semibold tabular-nums tracking-tight">
                      {kpi.value}
                    </p>
                  </CardContent>
                </Card>
              </Link>
            ))}
          </section>

          <section className="grid gap-6 lg:grid-cols-3">
            {/* Attention Queue */}
            <Card className="lg:col-span-2">
              <CardHeader>
                <CardTitle>Requires Attention</CardTitle>
                <CardDescription>
                  Pending reviews, open tasks, and shipment exceptions across your
                  organisation.
                </CardDescription>
              </CardHeader>
              <CardContent>
                <div className="divide-y divide-[var(--border)]">
                  {attentionItems.map((item) => (
                    <Link
                      key={item.label}
                      href={item.href}
                      className="flex items-center justify-between py-2.5 text-sm transition-colors hover:text-[var(--accent)]"
                    >
                      <span>{item.label}</span>
                      <span className="flex items-center gap-2 font-medium tabular-nums">
                        <span
                          className={
                            item.count > 0
                              ? "text-amber-700 dark:text-amber-400"
                              : "text-[var(--muted-foreground)]"
                          }
                        >
                          {item.count}
                        </span>
                        <ArrowRight className="h-3.5 w-3.5 text-[var(--muted-foreground)]" />
                      </span>
                    </Link>
                  ))}
                </div>
              </CardContent>
            </Card>

            {/* Quick Actions & PO Totals */}
            <div className="space-y-6">
              <Card>
                <CardHeader>
                  <CardTitle>Quick Actions</CardTitle>
                  <CardDescription>
                    Start a core workflow directly.
                  </CardDescription>
                </CardHeader>
                <CardContent className="space-y-2">
                  <Link href="/projects" className="block">
                    <Button
                      variant="outline"
                      size="sm"
                      className="w-full justify-start"
                    >
                      <Briefcase className="h-3.5 w-3.5" />
                      Create Trade Project
                    </Button>
                  </Link>
                  <Link href="/products/new" className="block">
                    <Button
                      variant="outline"
                      size="sm"
                      className="w-full justify-start"
                    >
                      <Package className="h-3.5 w-3.5" />
                      Add Product
                    </Button>
                  </Link>
                  <Link href="/documents" className="block">
                    <Button
                      variant="outline"
                      size="sm"
                      className="w-full justify-start"
                    >
                      <FileText className="h-3.5 w-3.5" />
                      Upload Document
                    </Button>
                  </Link>
                </CardContent>
              </Card>

              <Card>
                <CardHeader>
                  <CardTitle>Issued PO Volume</CardTitle>
                  <CardDescription>
                    Grouped by currency (never summed across currencies).
                  </CardDescription>
                </CardHeader>
                <CardContent>
                  {!data || data.po_totals_by_currency.length === 0 ? (
                    <p className="text-xs text-[var(--muted-foreground)]">
                      No issued Purchase Orders yet.
                    </p>
                  ) : (
                    <ul className="divide-y divide-[var(--border)] text-xs">
                      {data.po_totals_by_currency.map((row) => (
                        <li
                          key={row.currency}
                          className="flex items-center justify-between py-2"
                        >
                          <span className="font-medium">
                            {row.currency} ({row.count} POs)
                          </span>
                          <span className="font-semibold tabular-nums">
                            {row.total_amount.toLocaleString(undefined, {
                              minimumFractionDigits: 2,
                              maximumFractionDigits: 2,
                            })}
                          </span>
                        </li>
                      ))}
                    </ul>
                  )}
                </CardContent>
              </Card>
            </div>
          </section>
        </>
      )}
    </div>
  );
}
