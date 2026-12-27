import IconExternalLink from '@tabler/icons-react/icons/IconExternalLink';

export function ExternalLink({ href, children }: { href: string; children: string }) {
    return (
        <a
            href={href}
            target="_blank"
            rel="noopener noreferrer"
            className="flex min-h-11 items-center gap-2 font-semibold underline underline-offset-8"
        >
            {children}
            <IconExternalLink aria-hidden="true" className="size-5" />
            <span className="sr-only">(tab baru)</span>
        </a>
    );
}
