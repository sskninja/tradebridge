"use client";

import { useState } from "react";
import Link from "next/link";
import { usePathname, useRouter } from "next/navigation";
import {
  BarChart3,
  Bell,
  Briefcase,
  Building2,
  CheckSquare,
  ChevronRight,
  Database,
  FileText,
  FunctionSquare,
  Globe,
  History,
  LayoutDashboard,
  LogOut,
  Menu,
  MessageSquare,
  Package,
  PanelLeftClose,
  PanelLeftOpen,
  Plus,
  Settings,
  Sliders,
  Truck,
  X,
} from "lucide-react";
import { createClient } from "@/lib/supabase/client";
import { ThemeToggle } from "@/components/theme-toggle";
import { useActiveOrg } from "@/lib/use-active-org";
import { cn } from "@/lib/utils";

const NAV_GROUPS = [
  {
    label: "Workspace",
    items: [
      { href: "/dashboard", label: "Overview", icon: LayoutDashboard },
      { href: "/projects", label: "Trade Projects", icon: Briefcase },
      { href: "/products", label: "Products", icon: Package },
    ],
  },
  {
    label: "Trade Operations",
    items: [
      { href: "/suppliers", label: "Buyers & Suppliers", icon: Building2 },
      { href: "/shipments", label: "Shipments", icon: Truck },
    ],
  },
  {
    label: "Trade Intelligence",
    items: [
      { href: "/trade-intelligence", label: "Tariffs & Landed Cost", icon: Globe },
    ],
  },
  {
    label: "Configuration",
    items: [
      { href: "/configuration/formulas", label: "Formula Library", icon: FunctionSquare },
      { href: "/configuration/business-rules", label: "Business Rules", icon: Sliders },
      { href: "/data-governance", label: "Trade Rules & Sources", icon: Database },
      { href: "/configuration/history", label: "Versions & Change History", icon: History },
    ],
  },
  {
    label: "Resources",
    items: [
      { href: "/documents", label: "Documents", icon: FileText },
      { href: "/tasks", label: "Tasks", icon: CheckSquare },
      { href: "/reports", label: "Reports", icon: BarChart3 },
    ],
  },
  {
    label: "System",
    items: [
      { href: "/notifications", label: "Notifications", icon: Bell },
      { href: "/feedback", label: "Beta Feedback", icon: MessageSquare },
      { href: "/settings", label: "Settings", icon: Settings },
    ],
  },
];

function formatBreadcrumb(segment: string): string {
  if (segment.length > 20 && segment.includes("-")) return "Detail";
  return segment
    .split("-")
    .map((w) => w.charAt(0).toUpperCase() + w.slice(1))
    .join(" ");
}

export function AppShell({
  userEmail,
  children,
}: {
  userEmail: string | null;
  children: React.ReactNode;
}) {
  const pathname = usePathname();
  const router = useRouter();
  const { orgs, activeOrgId, setActiveOrgId } = useActiveOrg();
  const [collapsed, setCollapsed] = useState(false);
  const [mobileOpen, setMobileOpen] = useState(false);

  async function handleSignOut() {
    const supabase = createClient();
    await supabase.auth.signOut();
    router.push("/login");
    router.refresh();
  }

  const segments = pathname.split("/").filter(Boolean);

  const sidebarContent = (
    <div className="flex h-full flex-col bg-[var(--card)] text-[var(--foreground)]">
      <div className="border-b border-[var(--border)] px-4 py-3.5">
        <div className="flex items-center justify-between gap-2">
          <Link
            href="/dashboard"
            className={cn(
              "flex items-center gap-2 font-semibold tracking-tight",
              collapsed && "justify-center"
            )}
          >
            <span className="flex h-7 w-7 shrink-0 items-center justify-center rounded-md bg-[var(--primary)] text-xs font-bold text-[var(--primary-foreground)]">
              TB
            </span>
            {!collapsed && (
              <div className="leading-tight">
                <div className="text-sm">TradeBridge</div>
                <div className="text-[11px] font-normal text-[var(--muted-foreground)]">
                  India ↔ EU
                </div>
              </div>
            )}
          </Link>
          <button
            type="button"
            aria-label="Close navigation"
            onClick={() => setMobileOpen(false)}
            className="rounded-md p-1 text-[var(--muted-foreground)] hover:bg-[var(--muted)] lg:hidden"
          >
            <X className="h-4 w-4" />
          </button>
        </div>

        {!collapsed && (
          <div className="mt-3 space-y-1.5">
            {orgs.length > 0 ? (
              <select
                aria-label="Active organisation"
                value={activeOrgId}
                onChange={(e) => {
                  setActiveOrgId(e.target.value);
                  router.refresh();
                }}
                className="h-8 w-full rounded-md border border-[var(--border)] bg-[var(--background)] px-2.5 text-xs font-medium text-[var(--foreground)]"
              >
                {orgs.map((o) => (
                  <option key={o.id} value={o.id}>
                    {o.name} ({o.country_code})
                  </option>
                ))}
              </select>
            ) : (
              <Link
                href="/onboarding"
                onClick={() => setMobileOpen(false)}
                className="flex items-center gap-1.5 rounded-md border border-dashed border-[var(--border)] px-2.5 py-1.5 text-xs font-medium hover:bg-[var(--muted)]"
              >
                <Plus className="h-3.5 w-3.5" />
                Set up organisation
              </Link>
            )}
            <Link
              href="/onboarding"
              onClick={() => setMobileOpen(false)}
              className="inline-flex items-center gap-1 text-[11px] text-[var(--muted-foreground)] hover:text-[var(--foreground)]"
            >
              <Plus className="h-3 w-3" />
              New or join organisation
            </Link>
          </div>
        )}
      </div>

      <nav className="flex-1 space-y-4 overflow-y-auto px-3 py-4">
        {NAV_GROUPS.map((group) => (
          <div key={group.label} className="space-y-1">
            {!collapsed && (
              <div className="px-2.5 pb-1 text-[10px] font-semibold uppercase tracking-wider text-[var(--muted-foreground)]">
                {group.label}
              </div>
            )}
            {group.items.map((item) => {
              const Icon = item.icon;
              const active =
                pathname === item.href || pathname.startsWith(`${item.href}/`);
              return (
                <Link
                  key={item.href}
                  href={item.href}
                  title={collapsed ? item.label : undefined}
                  onClick={() => setMobileOpen(false)}
                  className={cn(
                    "flex items-center gap-2.5 rounded-md px-2.5 py-1.5 text-xs font-medium transition-colors",
                    collapsed && "justify-center px-2",
                    active
                      ? "bg-[var(--primary)] text-[var(--primary-foreground)]"
                      : "text-[var(--muted-foreground)] hover:bg-[var(--muted)] hover:text-[var(--foreground)]"
                  )}
                >
                  <Icon className="h-4 w-4 shrink-0" />
                  {!collapsed && <span className="truncate">{item.label}</span>}
                </Link>
              );
            })}
          </div>
        ))}
      </nav>

      <div className="border-t border-[var(--border)] p-3">
        {!collapsed && userEmail && (
          <p
            className="mb-2 truncate px-1 text-[11px] text-[var(--muted-foreground)]"
            title={userEmail}
          >
            {userEmail}
          </p>
        )}
        <button
          type="button"
          onClick={handleSignOut}
          title="Sign out"
          className={cn(
            "flex w-full items-center gap-2 rounded-md px-2.5 py-1.5 text-xs font-medium text-[var(--muted-foreground)] hover:bg-[var(--muted)] hover:text-[var(--foreground)]",
            collapsed && "justify-center"
          )}
        >
          <LogOut className="h-3.5 w-3.5 shrink-0" />
          {!collapsed && <span>Sign out</span>}
        </button>
      </div>
    </div>
  );

  return (
    <div className="flex min-h-screen bg-[var(--background)] text-[var(--foreground)]">
      {/* Desktop Sidebar */}
      <aside
        className={cn(
          "hidden shrink-0 border-r border-[var(--border)] transition-all duration-200 lg:block",
          collapsed ? "w-16" : "w-64"
        )}
      >
        {sidebarContent}
      </aside>

      {/* Mobile Drawer */}
      {mobileOpen && (
        <div className="fixed inset-0 z-50 flex lg:hidden">
          <div
            className="fixed inset-0 bg-slate-950/50"
            onClick={() => setMobileOpen(false)}
          />
          <aside className="relative z-10 w-72 max-w-[85vw] border-r border-[var(--border)]">
            {sidebarContent}
          </aside>
        </div>
      )}

      {/* Main Content Area */}
      <div className="flex min-w-0 flex-1 flex-col">
        <header className="sticky top-0 z-30 flex h-14 items-center justify-between gap-3 border-b border-[var(--border)] bg-[var(--card)]/95 px-4 backdrop-blur sm:px-6">
          <div className="flex min-w-0 items-center gap-2">
            <button
              type="button"
              aria-label="Open navigation"
              onClick={() => setMobileOpen(true)}
              className="rounded-md p-1.5 text-[var(--muted-foreground)] hover:bg-[var(--muted)] lg:hidden"
            >
              <Menu className="h-4 w-4" />
            </button>
            <button
              type="button"
              aria-label="Toggle sidebar"
              onClick={() => setCollapsed((prev) => !prev)}
              className="hidden rounded-md p-1.5 text-[var(--muted-foreground)] hover:bg-[var(--muted)] lg:inline-flex"
            >
              {collapsed ? (
                <PanelLeftOpen className="h-4 w-4" />
              ) : (
                <PanelLeftClose className="h-4 w-4" />
              )}
            </button>

            <nav
              aria-label="Breadcrumb"
              className="flex min-w-0 items-center gap-1 text-xs text-[var(--muted-foreground)]"
            >
              <Link
                href="/dashboard"
                className="hidden hover:text-[var(--foreground)] sm:inline"
              >
                Workspace
              </Link>
              {segments.map((seg, idx) => (
                <span key={`${seg}-${idx}`} className="flex items-center gap-1">
                  <ChevronRight className="hidden h-3 w-3 sm:inline" />
                  <span
                    className={cn(
                      "truncate",
                      idx === segments.length - 1 &&
                        "font-medium text-[var(--foreground)]"
                    )}
                  >
                    {formatBreadcrumb(seg)}
                  </span>
                </span>
              ))}
            </nav>
          </div>

          <div className="flex items-center gap-2">
            <Link
              href="/notifications"
              aria-label="Notifications"
              className="rounded-md border border-[var(--border)] p-1.5 text-[var(--muted-foreground)] hover:bg-[var(--muted)] hover:text-[var(--foreground)]"
            >
              <Bell className="h-4 w-4" />
            </Link>
            <ThemeToggle />
          </div>
        </header>

        <main className="mx-auto w-full max-w-7xl flex-1 px-4 py-6 sm:px-6 lg:px-8">
          {children}
        </main>
      </div>
    </div>
  );
}
