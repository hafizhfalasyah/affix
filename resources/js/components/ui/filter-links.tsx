import { Link } from '@inertiajs/react';

interface Props {
    label: string;
    links: { label: string; href: string; current: boolean }[];
}

export function FilterLinks({ label, links }: Props) {
    return (
        <nav aria-label={label} className="flex gap-6">
            {links.map((link) => (
                <Link
                    key={link.label}
                    href={link.href}
                    aria-current={link.current ? 'page' : undefined}
                    className="flex min-h-11 items-center border-b-3 border-transparent text-muted hover:text-ink aria-[current]:border-mark aria-[current]:font-semibold aria-[current]:text-ink"
                >
                    {link.label}
                </Link>
            ))}
        </nav>
    );
}
