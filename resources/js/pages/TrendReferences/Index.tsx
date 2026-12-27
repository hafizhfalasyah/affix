import { Head, Link } from '@inertiajs/react';

import { ButtonLink } from '@/components/ui/button';
import { PageHeader } from '@/components/ui/page-header';
import { type Paginated, Pagination } from '@/components/ui/pagination';
import { AppLayout } from '@/layouts/app-layout';

interface ReferenceRow {
    id: number;
    hook_note: string;
    format_note: string;
    product_name: string | null;
}

function Row({ reference }: { reference: ReferenceRow }) {
    const details = [
        { label: 'Format', value: reference.format_note },
        { label: 'Produk', value: reference.product_name ?? 'Semua produk' },
    ];

    return (
        <li className="group relative grid gap-x-8 gap-y-3 border-t border-hair py-5 lg:grid-cols-[minmax(0,5fr)_minmax(0,7fr)]">
            <h2 className="line-clamp-3 text-lead font-semibold wrap-anywhere">
                <Link
                    href={`/trend-references/${reference.id}/edit`}
                    className="underline-offset-4 group-hover:underline after:absolute after:inset-0"
                >
                    {reference.hook_note}
                </Link>
            </h2>
            <dl className="grid gap-x-8 gap-y-3 md:grid-cols-[minmax(0,2fr)_minmax(0,1fr)]">
                {details.map(({ label, value }) => (
                    <div key={label} className="min-w-0">
                        <dt className="text-sm text-muted">{label}</dt>
                        <dd className="line-clamp-3 wrap-anywhere">{value}</dd>
                    </div>
                ))}
            </dl>
        </li>
    );
}

export default function Index({ references }: { references: Paginated<ReferenceRow> }) {
    return (
        <div data-solid-bar className="flex flex-col gap-10 px-5 pt-20 pb-20 md:px-10 md:pt-32">
            <Head title="Riset" />

            <div className="flex flex-wrap items-end justify-between gap-x-10 gap-y-6">
                <PageHeader title="Riset">Catatan video yang sedang ramai.</PageHeader>
                {references.total > 0 && <ButtonLink href="/trend-references/create">Tambah catatan</ButtonLink>}
            </div>

            {references.total === 0 ? (
                <div className="flex flex-col items-start gap-6 border-t border-hair py-10">
                    <p className="max-w-[44ch] text-lead">
                        Belum ada catatan. Cari satu video yang ramai, lalu tulis hook dan formatnya. AI memakainya saat
                        membuat ide.
                    </p>
                    <ButtonLink href="/trend-references/create">Tambah catatan</ButtonLink>
                </div>
            ) : (
                <ul>
                    {references.data.map((reference) => (
                        <Row key={reference.id} reference={reference} />
                    ))}
                </ul>
            )}

            <Pagination page={references} />
        </div>
    );
}

Index.layout = AppLayout;
