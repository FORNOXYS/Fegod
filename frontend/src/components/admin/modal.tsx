"use client";

import { useEffect, type ReactNode } from "react";
import { X } from "lucide-react";
import { cn } from "@/lib/utils";

export function Modal({
  open,
  onClose,
  title,
  description,
  children,
  footer,
  width = "md",
}: {
  open: boolean;
  onClose: () => void;
  title: string;
  description?: string;
  children: ReactNode;
  footer?: ReactNode;
  width?: "sm" | "md" | "lg";
}) {
  useEffect(() => {
    if (!open) return;
    const handler = (e: KeyboardEvent) => {
      if (e.key === "Escape") onClose();
    };
    window.addEventListener("keydown", handler);
    return () => window.removeEventListener("keydown", handler);
  }, [open, onClose]);

  if (!open) return null;

  const widthClass =
    width === "sm" ? "max-w-md" : width === "lg" ? "max-w-2xl" : "max-w-lg";

  return (
    <div
      className="fixed inset-0 z-50 bg-[#0a0c0fcc] flex items-center justify-center p-4"
      onClick={onClose}
    >
      <div
        className={cn(
          "w-full bg-surface border border-border-hi rounded-[14px] shadow-[0_24px_60px_rgba(0,0,0,0.6)]",
          widthClass,
        )}
        onClick={(e) => e.stopPropagation()}
      >
        <div className="flex items-start justify-between gap-3 px-6 py-5 border-b border-border-std">
          <div>
            <h2 className="font-syne text-[1.05rem] font-extrabold text-text1 tracking-tight">
              {title}
            </h2>
            {description && (
              <p className="text-[0.8rem] text-text2 mt-1">{description}</p>
            )}
          </div>
          <button
            type="button"
            onClick={onClose}
            className="text-text3 hover:text-text1 transition-colors p-1 -m-1"
          >
            <X size={16} />
          </button>
        </div>
        <div className="px-6 py-5">{children}</div>
        {footer && (
          <div className="flex items-center justify-end gap-2 px-6 py-4 border-t border-border-std">
            {footer}
          </div>
        )}
      </div>
    </div>
  );
}
