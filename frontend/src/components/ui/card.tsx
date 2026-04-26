import * as React from 'react'
import { cn } from '@/lib/utils'

function CardCap({ className, ...props }: React.HTMLAttributes<HTMLDivElement>) {
  return (
    <div
      className={cn(
        'h-0.5 rounded-t-sm bg-gradient-to-r from-transparent via-accent to-transparent',
        'shadow-[0_0_18px_2px_rgba(240,136,62,0.18)]',
        className,
      )}
      {...props}
    />
  )
}

function CardBody({ className, ...props }: React.HTMLAttributes<HTMLDivElement>) {
  return (
    <div
      className={cn(
        'bg-surface border border-t-0 border-border-hi rounded-b-[14px] p-10',
        className,
      )}
      {...props}
    />
  )
}

function Card({ className, ...props }: React.HTMLAttributes<HTMLDivElement>) {
  return (
    <div className={cn('w-full', className)} {...props} />
  )
}

export { Card, CardCap, CardBody }
