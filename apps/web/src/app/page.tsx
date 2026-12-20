import Link from "next/link";
import { ArrowRight, FileCheck, Globe, ShieldCheck } from "lucide-react";
import { ThemeToggle } from "@/components/theme-toggle";

export default function HomePage() {
  return (
    <main className="mx-auto flex min-h-screen max-w-5xl flex-col justify-center px-6 py-16">
      <div className="mb-4 flex items-center justify-between">
        <div className="inline-flex w-fit items-center gap-2 rounded-full border border-slate-200 bg-white px-3 py-1 text-xs font-medium text-slate-700">
          <Globe className="h-3.5 w-3.5 text-slate-600" />
          India–EU Cross-Border Trade Workspace
        </div>
        <ThemeToggle />
      </div>

      <h1 className="text-4xl font-semibold tracking-tight text-slate-900 sm:text-5xl">
        TradeBridge
      </h1>
      <p className="mt-4 max-w-2xl text-base leading-relaxed text-slate-600">
        Practical trade workflows for Indian manufacturers and European
        importers—starting with textiles, apparel, and home furnishings on the
        India → Germany corridor.
      </p>

      <div className="mt-8 flex flex-wrap gap-3">
        <Link
          href="/dashboard"
          className="inline-flex items-center gap-2 rounded-md bg-slate-900 px-4 py-2.5 text-sm font-medium text-white hover:bg-slate-800"
        >
          Open Workspace
          <ArrowRight className="h-4 w-4" />
        </Link>
        <Link
          href="/login"
          className="inline-flex items-center gap-2 rounded-md border border-slate-300 bg-white px-4 py-2.5 text-sm font-medium text-slate-700 hover:bg-slate-100"
        >
          Sign In
        </Link>
      </div>

      <section className="mt-12 grid gap-4 sm:grid-cols-3">
        <div className="rounded-lg border border-slate-200 bg-white p-5">
          <ShieldCheck className="h-5 w-5 text-slate-700" />
          <h2 className="mt-3 text-sm font-semibold text-slate-900">
            Deterministic Tariff & FTA
          </h2>
          <p className="mt-1 text-xs leading-relaxed text-slate-600">
            Source-backed MFN vs. FTA duty comparisons with versioned legal
            status and explicit data-availability checks.
          </p>
        </div>

        <div className="rounded-lg border border-slate-200 bg-white p-5">
          <FileCheck className="h-5 w-5 text-slate-700" />
          <h2 className="mt-3 text-sm font-semibold text-slate-900">
            Origin & Compliance
          </h2>
          <p className="mt-1 text-xs leading-relaxed text-slate-600">
            Chapter 3 Rules of Origin assessments, supplier declarations, and
            EU textile requirements (Reg 1007/2011, REACH, GPSR).
          </p>
        </div>

        <div className="rounded-lg border border-slate-200 bg-white p-5">
          <Globe className="h-5 w-5 text-slate-700" />
          <h2 className="mt-3 text-sm font-semibold text-slate-900">
            Bilateral Trade Projects
          </h2>
          <p className="mt-1 text-xs leading-relaxed text-slate-600">
            Shared exporter–importer workspaces for products, private
            documents, quotations, POs, and shipment milestones.
          </p>
        </div>
      </section>
    </main>
  );
}
