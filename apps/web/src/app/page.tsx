import Link from "next/link";
import {
  ArrowRight,
  Briefcase,
  FileCheck,
  Globe,
  Package,
  ShieldCheck,
  Truck,
} from "lucide-react";
import { ThemeToggle } from "@/components/theme-toggle";

export default function HomePage() {
  return (
    <main className="mx-auto flex min-h-screen max-w-5xl flex-col justify-center px-6 py-14">
      <div className="mb-6 flex items-center justify-between">
        <div className="inline-flex w-fit items-center gap-2 rounded-full border border-slate-200 bg-white px-3 py-1 text-xs font-medium text-slate-700 dark:border-slate-800 dark:bg-slate-900 dark:text-slate-300">
          <Globe className="h-3.5 w-3.5 text-slate-600 dark:text-slate-400" />
          India–EU Cross-Border Trade Workspace · Controlled Beta
        </div>
        <ThemeToggle />
      </div>

      <h1 className="text-4xl font-semibold tracking-tight text-slate-900 dark:text-slate-100 sm:text-5xl">
        TradeBridge
      </h1>
      <p className="mt-4 max-w-2xl text-base leading-relaxed text-slate-600 dark:text-slate-300">
        Replace scattered spreadsheets, email threads, and WhatsApp attachments
        with a single structured workspace for Indian textile, apparel, and home
        furnishing exporters and European importers.
      </p>

      <div className="mt-8 flex flex-wrap gap-3">
        <Link
          href="/register?role=EXPORTER"
          className="inline-flex items-center gap-2 rounded-md bg-slate-900 px-4 py-2.5 text-sm font-medium text-white hover:bg-slate-800 dark:bg-slate-100 dark:text-slate-900 dark:hover:bg-slate-200"
        >
          Join as an Exporter
          <ArrowRight className="h-4 w-4" />
        </Link>
        <Link
          href="/register?role=IMPORTER"
          className="inline-flex items-center gap-2 rounded-md border border-slate-300 bg-white px-4 py-2.5 text-sm font-medium text-slate-800 hover:bg-slate-100 dark:border-slate-700 dark:bg-slate-900 dark:text-slate-100 dark:hover:bg-slate-800"
        >
          Join as an Importer
        </Link>
        <Link
          href="/login"
          className="inline-flex items-center gap-2 rounded-md border border-slate-300 bg-white px-4 py-2.5 text-sm font-medium text-slate-700 hover:bg-slate-100 dark:border-slate-700 dark:bg-slate-900 dark:text-slate-200 dark:hover:bg-slate-800"
        >
          Sign In
        </Link>
      </div>

      {/* Buyer vs Exporter Workflows */}
      <section className="mt-12 grid gap-4 sm:grid-cols-2">
        <div className="rounded-lg border border-slate-200 bg-white p-5 dark:border-slate-800 dark:bg-slate-900">
          <Package className="h-5 w-5 text-slate-700 dark:text-slate-300" />
          <h2 className="mt-3 text-sm font-semibold text-slate-900 dark:text-slate-100">
            For Indian Exporters & Manufacturers
          </h2>
          <p className="mt-1.5 text-xs leading-relaxed text-slate-600 dark:text-slate-400">
            Maintain product specs and fibre compositions, respond to buyer RFQs
            with structured quotations, share private compliance/origin
            evidence, acknowledge Purchase Orders, and update shipment
            milestones.
          </p>
        </div>

        <div className="rounded-lg border border-slate-200 bg-white p-5 dark:border-slate-800 dark:bg-slate-900">
          <Briefcase className="h-5 w-5 text-slate-700 dark:text-slate-300" />
          <h2 className="mt-3 text-sm font-semibold text-slate-900 dark:text-slate-100">
            For European Importers & Sourcing Teams
          </h2>
          <p className="mt-1.5 text-xs leading-relaxed text-slate-600 dark:text-slate-400">
            Create sourcing projects, invite Indian suppliers, compare quotes
            side by side (with explicit currency and shipping warnings), review
            preliminary landed-cost estimates, issue POs, and track deliveries.
          </p>
        </div>
      </section>

      {/* Core Capabilities */}
      <section className="mt-6 grid gap-4 sm:grid-cols-3">
        <div className="rounded-lg border border-slate-200 bg-white p-5 dark:border-slate-800 dark:bg-slate-900">
          <ShieldCheck className="h-5 w-5 text-slate-700 dark:text-slate-300" />
          <h3 className="mt-3 text-sm font-semibold text-slate-900 dark:text-slate-100">
            Source-Backed Trade Data
          </h3>
          <p className="mt-1 text-xs leading-relaxed text-slate-600 dark:text-slate-400">
            Displays MFN vs. FTA status with explicit effective dates and
            verification flags—missing rates are never silently shown as 0%.
          </p>
        </div>

        <div className="rounded-lg border border-slate-200 bg-white p-5 dark:border-slate-800 dark:bg-slate-900">
          <FileCheck className="h-5 w-5 text-slate-700 dark:text-slate-300" />
          <h3 className="mt-3 text-sm font-semibold text-slate-900 dark:text-slate-100">
            Origin, Compliance & Vault
          </h3>
          <p className="mt-1 text-xs leading-relaxed text-slate-600 dark:text-slate-400">
            Organise supplier declarations, EU textile/REACH/GPSR checklists,
            and private commercial documents with scoped access.
          </p>
        </div>

        <div className="rounded-lg border border-slate-200 bg-white p-5 dark:border-slate-800 dark:bg-slate-900">
          <Truck className="h-5 w-5 text-slate-700 dark:text-slate-300" />
          <h3 className="mt-3 text-sm font-semibold text-slate-900 dark:text-slate-100">
            POs & Shipment Milestones
          </h3>
          <p className="mt-1 text-xs leading-relaxed text-slate-600 dark:text-slate-400">
            Move from accepted quotation to issued Purchase Order, freight cost
            tracking, and delivery milestones in one shared project.
          </p>
        </div>
      </section>

      <footer className="mt-10 rounded-lg border border-slate-200 bg-slate-50 p-4 text-xs leading-relaxed text-slate-600 dark:border-slate-800 dark:bg-slate-900/60 dark:text-slate-400">
        <strong>Beta Notice:</strong> TradeBridge provides preliminary workflow
        and trade-data tools. It does not issue customs rulings, legal advice,
        guaranteed duty savings, or regulatory compliance certifications. Final
        classification, origin eligibility, and customs clearance remain the
        responsibility of the importer/exporter and their licensed customs
        broker.
      </footer>
    </main>
  );
}
