"use client";

import Link from "next/link";
import { usePathname, useRouter } from "next/navigation";
import {
  BarChart3,
  Bell,
  Briefcase,
  Building2,
  CheckSquare,
  FileText,
  Globe,
  LayoutDashboard,
  LogOut,
  Package,
  Plus,
  Settings,
  Truck,
} from "lucide-react";
import { createClient } from "@/lib/supabase/client";
import { ThemeToggle } from "@/components/theme-toggle";
import { useActiveOrg } from "@/lib/use-active-org";

const NAV_ITEMS = [
  { href: "/dashboard", label: "Dashboard", icon: LayoutDashboard },
  { href: "/products", label: "Products", icon: Package },
  { href: "/trade-intelligence", label: "Trade Intelligence", icon: Globe },
  { href: "/projects", label: "Trade Projects", icon: Briefcase },
  { href: "/shipments", label: "Shipments", icon: Truck },
  { href: "/tasks", label: "Tasks", icon: CheckSquare },
  { href: "/notifications", label: "Notifications", icon: Bell },
  { href: "/documents", label: "Documents", icon: FileText },
  { href: "/reports", label: "Reports", icon: BarChart3 },
  { href: "/suppliers", label: "Suppliers", icon: Building2 },
  { href: "/data-governance", label: "Data Sources", icon: FileText },
  { href: "/feedback", label: "Beta Feedback", icon: Bell },
  { href: "/settings", label: "Settings", icon: Settings },
];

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

  async function handleSignOut() {
    const supabase = createClient();
    await supabase.auth.signOut();
    router.push("/login");
    router.refresh();
  }

  return (
    <div className="flex min-h-screen bg-slate-50">
      <aside className="flex w-64 flex-col border-r border-slate-200 bg-white">
        <div className="border-b border-slate-200 px-5 py-4">
          <Link href="/dashboard" className="text-base font-semibold text-slate-900">
            TradeBridge
          </Link>
          <p className="text-xs text-slate-500">India ↔ EU Workspace</p>

          <div className="mt-3 space-y-1.5">
            {orgs.length > 0 ? (
              <select
                aria-label="Active organisation"
                value={activeOrgId}
                onChange={(e) => {
                  setActiveOrgId(e.target.value);
                  router.refresh();
                }}
                className="w-full rounded-md border border-slate-300 bg-slate-50 px-2.5 py-1.5 text-xs font-medium text-slate-800"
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
                className="flex items-center gap-1.5 rounded-md border border-dashed border-slate-300 px-2.5 py-1.5 text-xs font-medium text-slate-700 hover:bg-slate-50"
              >
                <Plus className="h-3.5 w-3.5" />
                Set up organisation
              </Link>
            )}
            <Link
              href="/onboarding"
              className="inline-flex items-center gap-1 text-[11px] text-slate-500 hover:text-slate-800"
            >
              <Plus className="h-3 w-3" />
              New or join organisation
            </Link>
          </div>
        </div>

        <nav className="flex-1 space-y-1 px-3 py-4">
          {NAV_ITEMS.map((item) => {
            const Icon = item.icon;
            const active = pathname === item.href || pathname.startsWith(`${item.href}/`);
            return (
              <Link
                key={item.href}
                href={item.href}
                className={`flex items-center gap-2.5 rounded-md px-3 py-2 text-sm font-medium ${
                  active
                    ? "bg-slate-900 text-white"
                    : "text-slate-700 hover:bg-slate-100"
                }`}
              >
                <Icon className="h-4 w-4" />
                {item.label}
              </Link>
            );
          })}
        </nav>

        <div className="border-t border-slate-200 p-4">
          <div className="mb-3 flex items-center justify-between">
            <span className="text-xs text-slate-500">Theme</span>
            <ThemeToggle />
          </div>
          {userEmail && (
            <p className="truncate text-xs text-slate-600" title={userEmail}>
              {userEmail}
            </p>
          )}
          <button
            type="button"
            onClick={handleSignOut}
            className="mt-2 flex w-full items-center gap-2 rounded-md px-2 py-1.5 text-xs font-medium text-slate-700 hover:bg-slate-100"
          >
            <LogOut className="h-3.5 w-3.5" />
            Sign out
          </button>
        </div>
      </aside>

      <main className="flex-1 px-8 py-6">{children}</main>
    </div>
  );
}
