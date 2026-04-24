import * as React from 'react'
import { cva, type VariantProps } from 'class-variance-authority'
import { cn } from '@/lib/utils'

const badgeVariants = cva(
  'inline-flex items-center gap-1.5 rounded-full font-syne text-xs font-bold uppercase tracking-widest px-3 py-1',
  {
    variants: {
      variant: {
        version:
          'bg-accent/10 text-accent border border-accent/22 font-mono text-[0.68rem] tracking-[0.06em] normal-case',
        playing: 'bg-[#14532d44] text-c-green border border-[#16a34a44]',
        paused: 'bg-[#78350f44] text-c-amber border border-[#d9770644]',
        idle: 'bg-elevated text-text2 border border-border-hi',
        loop: 'font-mono text-[0.75rem] normal-case text-text2 bg-elevated border border-border-hi',
        loopActive:
          'font-mono text-[0.75rem] normal-case text-accent border border-accent/40 bg-elevated',
      },
    },
    defaultVariants: {
      variant: 'idle',
    },
  },
)

export interface BadgeProps
  extends React.HTMLAttributes<HTMLSpanElement>,
    VariantProps<typeof badgeVariants> {}

function Badge({ className, variant, ...props }: BadgeProps) {
  return <span className={cn(badgeVariants({ variant }), className)} {...props} />
}

export { Badge, badgeVariants }
