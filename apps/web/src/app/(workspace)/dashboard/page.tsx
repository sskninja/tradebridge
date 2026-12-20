import Link from "next/link";

const SUMMARY_CARDS = [
  { label: "Active Trade Projects", value: "0", href: "/projects" },
  { label: "Pending Tasks", value: "0", href: "/projects" },
  { label: "Missing Documents", value: "0", href: "/documents" },
  { label: "Expiring Documents", value: "0", href: "/documents" },
];

export default function DashboardPage() {
  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-2xl font-semibold text-slate-900">Dashboard</h1>
          <p className="text-sm text-slate-600">
            Overview of active India–EU trade projects, tasks, and compliance readiness.
          </p>
        </div>
        <Link
          href="/projects"
          className="rounded-md bg-slate-900 px-3.5 py-2 text-sm font-medium text-white hover:bg-slate-800"
        >
          New Trade Project
        </Link>
      </div>

      <section className="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
        {SUMMARY_CARDS.map((card) => (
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

      <section className="grid gap-6 lg:grid-cols-2">
        <div className="rounded-lg border border-slate-200 bg-white p-5">
          <h2 className="text-sm font-semibold text-slate-900">
            Recent Activity
          </h2>
          <p className="mt-3 text-sm text-slate-500">
            No activity recorded yet. Create an organisation in Settings or add
            your first product to begin.
          </p>
        </div>

        <div className="rounded-lg border border-slate-200 bg-white p-5">
          <h2 className="text-sm font-semibold text-slate-900">
            Important Shipment Milestones
          </h2>
          <p className="mt-3 text-sm text-slate-500">
            No upcoming shipment milestones. Milestones appear once a trade
            project is active.
          </p>
        </div>
      </section>
    </div>
  );
}
