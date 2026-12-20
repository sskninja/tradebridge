import * as React from "react";
import { cn } from "@/lib/utils";

export function Alert({
  variant = "default",
  className,
  ...props
}: React.HTMLAttributes<HTMLDivElement> & {
  variant?: "default" | "warning" | "destructive" | "success";
}) {
  const variantClasses = {
    default:
      "border-[var(--border)] bg-[var(--card)] text-[var(--foreground)]",
    warning:
      "border-amber-200 bg-amber-50 text-amber-900 dark:border-amber-900 dark:bg-amber-950/40 dark:text-amber-200",
    destructive:
      "border-rose-200 bg-rose-50 text-rose-900 dark:border-rose-900 dark:bg-rose-950/40 dark:text-rose-200",
    success:
      "border-emerald-200 bg-emerald-50 text-emerald-900 dark:border-emerald-900 dark:bg-emerald-950/40 dark:text-emerald-200",
  }[variant];

  return (
    <div
      role="alert"
      className={cn(
        "rounded-md border px-4 py-3 text-xs leading-relaxed",
        variantClasses,
        className
      )}
      {...props}
    />
  );
}
