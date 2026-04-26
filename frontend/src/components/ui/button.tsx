import * as React from 'react'
import { Slot } from '@radix-ui/react-slot'
import { cva, type VariantProps } from 'class-variance-authority'
import { cn } from '@/lib/utils'

const buttonVariants = cva(
  'inline-flex items-center justify-center gap-2 rounded-lg font-syne font-bold text-sm transition-all duration-150 disabled:opacity-25 disabled:cursor-default',
  {
    variants: {
      variant: {
        primary:
          'bg-accent text-[#0a0c0f] hover:-translate-y-0.5 hover:bg-accent-hover hover:shadow-[0_8px_24px_rgba(240,136,62,0.25)] active:translate-y-0',
        secondary:
          'bg-transparent text-accent border border-accent/35 hover:-translate-y-0.5 hover:bg-accent/10 hover:border-accent/60 active:translate-y-0',
        elevated:
          'bg-elevated border border-border-hi text-text1 hover:bg-[#1c2128] hover:border-border-hi active:scale-[0.97]',
        destructive:
          'bg-elevated border border-border-hi text-text1 hover:border-c-red/40 hover:text-c-red active:scale-[0.97]',
      },
      size: {
        default: 'px-5 py-2.5',
        sm: 'px-3.5 py-2 text-xs',
        icon: 'p-2',
      },
    },
    defaultVariants: {
      variant: 'primary',
      size: 'default',
    },
  },
)

export interface ButtonProps
  extends React.ButtonHTMLAttributes<HTMLButtonElement>,
    VariantProps<typeof buttonVariants> {
  asChild?: boolean
}

const Button = React.forwardRef<HTMLButtonElement, ButtonProps>(
  ({ className, variant, size, asChild = false, ...props }, ref) => {
    const Comp = asChild ? Slot : 'button'
    return <Comp className={cn(buttonVariants({ variant, size, className }))} ref={ref} {...props} />
  },
)
Button.displayName = 'Button'

export { Button, buttonVariants }
