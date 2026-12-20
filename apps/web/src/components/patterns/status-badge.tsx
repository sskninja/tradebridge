import { Badge } from "@/components/ui/badge";

const SUCCESS_STATUSES = new Set([
  "VERIFIED",
  "CONFIRMED",
  "ACCEPTED",
  "ACKNOWLEDGED",
  "DELIVERED",
  "COMPLETED",
  "IN_FORCE",
  "COMMITTED",
  "PUBLISHED",
  "READY",
]);

const WARNING_STATUSES = new Set([
  "DRAFT",
  "SENT",
  "SUBMITTED",
  "ISSUED",
  "PENDING",
  "INVITED",
  "IN_TRANSIT",
  "IN_REVIEW",
  "NEEDS_HUMAN_REVIEW",
  "PENDING_HUMAN_REVIEW",
  "REQUIRES_SOURCE_VERIFICATION",
  "PREFERENTIAL_PENDING_ORIGIN",
  "SIGNED",
  "OUTDATED",
  "PREVIEWED",
]);

const DESTRUCTIVE_STATUSES = new Set([
  "REJECTED",
  "CANCELLED",
  "DECLINED",
  "FAILED",
  "RETRACTED",
  "UNAVAILABLE",
  "DATA_UNAVAILABLE",
  "EXCEPTION",
  "SUSPENDED",
  "TERMINATED",
]);

export function StatusBadge({ status }: { status: string }) {
  const normalized = status.toUpperCase();
  const variant = SUCCESS_STATUSES.has(normalized)
    ? "success"
    : DESTRUCTIVE_STATUSES.has(normalized)
      ? "destructive"
      : WARNING_STATUSES.has(normalized)
        ? "warning"
        : "secondary";

  return <Badge variant={variant}>{status.replaceAll("_", " ")}</Badge>;
}
