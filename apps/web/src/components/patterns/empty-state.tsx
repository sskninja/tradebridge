import * as React from "react";
import { Card } from "@/components/ui/card";

export function EmptyState({
  title,
  description,
  action,
}: {
  title: string;
  description: string;
  action?: React.ReactNode;
}) {
  return (
    <Card className="flex flex-col items-center justify-center px-6 py-10 text-center">
      <p className="text-sm font-medium text-[var(--foreground)]">{title}</p>
      <p className="mt-1 max-w-md text-xs text-[var(--muted-foreground)]">
        {description}
      </p>
      {action && <div className="mt-4">{action}</div>}
    </Card>
  );
}
