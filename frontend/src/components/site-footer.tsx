import Link from 'next/link'

interface FooterLink {
  href: string
  label: string
  external?: boolean
}

interface SiteFooterProps {
  links: FooterLink[]
}

export function SiteFooter({ links }: SiteFooterProps) {
  return (
    <footer className="flex items-center justify-center flex-wrap gap-x-2 gap-y-0.5 text-[0.74rem] text-text3 mt-1">
      {links.map((link, i) => (
        <span key={link.href} className="flex items-center gap-2">
          {i > 0 && <span className="text-border-hi select-none">·</span>}
          <Link
            href={link.href}
            {...(link.external ? { target: '_blank', rel: 'noopener noreferrer' } : {})}
            className="text-text3 no-underline transition-colors duration-150 hover:text-c-blue"
          >
            {link.label}
          </Link>
        </span>
      ))}
    </footer>
  )
}
