import type { ReactNode } from "react";

export function PageHeader({
  title,
  description,
  action,
}: {
  title: string;
  description?: string;
  action?: ReactNode;
}) {
  return (
    <header className="flex items-start justify-between gap-4 mb-7">
      <div>
        <h1 className="font-syne text-[1.45rem] font-extrabold text-text1 tracking-tight">
          {title}
        </h1>
        {description && (
          <p className="text-[0.85rem] leading-relaxed text-text2 mt-1.5">
            {description}
          </p>
        )}
      </div>
      {action && <div className="shrink-0">{action}</div>}
    </header>
  );
}
