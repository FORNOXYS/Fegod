import * as React from 'react'
import { cn } from '@/lib/utils'

export type InputProps = React.InputHTMLAttributes<HTMLInputElement>

const Input = React.forwardRef<HTMLInputElement, InputProps>(({ className, ...props }, ref) => {
  return (
    <input
      ref={ref}
      className={cn(
        'flex-1 bg-surface border border-border-hi rounded-[10px] text-text1 text-[13px]',
        'px-3.5 py-2.5 outline-none transition-colors duration-150',
        'placeholder:text-text3 focus:border-accent font-mono',
        className,
      )}
      {...props}
    />
  )
})
Input.displayName = 'Input'

export { Input }
