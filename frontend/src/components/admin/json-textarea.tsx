"use client";

export function JsonTextarea({
  value,
  onChange,
  rows = 6,
}: {
  value: string;
  onChange: (next: string) => void;
  rows?: number;
}) {
  return (
    <textarea
      value={value}
      onChange={(e) => onChange(e.target.value)}
      rows={rows}
      spellCheck={false}
      className="w-full bg-surface border border-border-hi rounded-[10px] text-text1 text-[0.78rem] font-mono px-3.5 py-2.5 outline-none transition-colors duration-150 placeholder:text-text3 focus:border-accent resize-y"
      placeholder='{"example": true}'
    />
  );
}
