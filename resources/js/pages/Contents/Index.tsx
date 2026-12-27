import { Head, Link, router } from '@inertiajs/react';
import { type FormEvent, useState } from 'react';

import { Button, ButtonLink } from '@/components/ui/button';
import { FormSection } from '@/components/ui/form-section';
import { PageHeader } from '@/components/ui/page-header';
import { type Paginated, Pagination } from '@/components/ui/pagination';
import { SelectField } from '@/components/ui/select-field';
import { AppLayout } from '@/layouts/app-layout';
import { formatDateTime } from '@/lib/date';
import type { ProductOption } from '@/types/product-option';

interface ContentRow {
    id: number;
    title: string;
    product_name: string;
    mode_label: string | null;
    planned_at: string | null;
    published_at: string | null;
}

interface Group {
    status: string;
    label: string;
    count: number;
    contents: ContentRow[];
}

interface Props {
    groups: Group[];
    /** One whole status, or `null` for the board. */
    contents: Paginated<ContentRow> | null;
    status: string | null;
    status_label: string | null;
    mode: string | null;
    product_options: ProductOption[];
    product: ProductOption | null;
}

interface Filters {
    status: string;
    mode: string;
    product: string;
}

const listUrl = (filters: Filters) => {
    const query = new URLSearchParams(Object.entries(filters).filter(([, value]) => value !== ''));
    return query.size > 0 ? `/contents?${query}` : '/contents';
};

function FilterForm({ applied, products }: { applied: Filters; products: ProductOption[] }) {
    const [mode, setMode] = useState(applied.mode);
    const [product, setProduct] = useState(applied.product);

    const apply = (event: FormEvent) => {
        event.preventDefault();
        router.get(listUrl({ ...applied, mode, product }), {}, { preserveState: true });
    };

    return (
        <form
            role="search"
            aria-label="Saring konten"
            onSubmit={apply}
            className="grid items-end gap-x-6 gap-y-4 md:grid-cols-[minmax(0,1fr)_minmax(0,1fr)_auto] lg:max-w-4xl"
        >
            <SelectField
                id="product"
                label="Produk"
                value={product}
                onChange={(event) => setProduct(event.target.value)}
            >
                <option value="">Semua produk</option>
                {products.map(({ id, name }) => (
                    <option key={id} value={id}>
                        {name}
                    </option>
                ))}
            </SelectField>
            <SelectField id="mode" label="Mode" value={mode} onChange={(event) => setMode(event.target.value)}>
                <option value="">Semua mode</option>
                <option value="manual">Manual</option>
                <option value="ai">AI</option>
            </SelectField>
            <div className="flex min-h-14 items-center">
                <Button variant="plain" type="submit">
                    Terapkan saringan
                </Button>
            </div>
        </form>
    );
}

function when({ planned_at, published_at }: ContentRow) {
    if (published_at) {
        return `Tayang ${formatDateTime(published_at)}`;
    }
    return planned_at && `Rencana ${formatDateTime(planned_at)}`;
}

function Rows({ contents }: { contents: ContentRow[] }) {
    return (
        <ul>
            {contents.map((content) => (
                <li
                    key={content.id}
                    className="group relative flex min-h-11 flex-col gap-1 border-t border-hair py-4 wrap-anywhere first:border-t-0 first:pt-0"
                >
                    <h3 className="font-semibold">
                        <Link
                            href={`/contents/${content.id}`}
                            className="underline-offset-4 group-hover:underline after:absolute after:inset-0"
                        >
                            {content.title}
                        </Link>
                    </h3>
                    <p className="text-sm text-muted">
                        {[content.product_name, content.mode_label && `Mode ${content.mode_label}`, when(content)]
                            .filter(Boolean)
                            .join(' · ')}
                    </p>
                </li>
            ))}
        </ul>
    );
}

function Empty({ filtered, status }: { filtered: boolean; status: string }) {
    return (
        <div className="flex flex-col items-start gap-6 border-t border-hair py-10">
            <p className="max-w-[44ch] text-lead">
                {filtered
                    ? 'Tidak ada konten yang cocok dengan saringan ini.'
                    : 'Belum ada konten di sini. Pilih satu ide untuk mulai membuat videonya.'}
            </p>
            {filtered ? (
                <ButtonLink variant="plain" href={listUrl({ status, mode: '', product: '' })}>
                    Hapus saringan
                </ButtonLink>
            ) : (
                <ButtonLink href="/ideas">Buka Ide</ButtonLink>
            )}
        </div>
    );
}

export default function Index({ groups, contents, status, status_label, mode, product_options, product }: Props) {
    const applied = { status: status ?? '', mode: mode ?? '', product: product?.id.toString() ?? '' };
    const filtered = applied.mode !== '' || applied.product !== '';
    const filled = groups.filter(({ count }) => count > 0);
    const empty = groups.filter(({ count }) => count === 0).map(({ label }) => label);

    return (
        <div data-solid-bar className="flex flex-col gap-10 px-5 pt-20 pb-20 md:px-10 md:pt-32">
            <Head title={status_label ? `Konten ${status_label}` : 'Konten'} />

            <PageHeader title="Konten">Papan video menurut status.</PageHeader>
            <FilterForm applied={applied} products={product_options} />

            {contents ? (
                <section aria-labelledby="satu-status" className="flex flex-col gap-4">
                    <div className="flex flex-wrap items-center justify-between gap-x-8 gap-y-1">
                        <h2 id="satu-status" className="text-lead font-semibold">
                            {status_label}, {contents.total} konten
                        </h2>
                        <ButtonLink variant="plain" href={listUrl({ ...applied, status: '' })}>
                            Lihat semua status
                        </ButtonLink>
                    </div>
                    {contents.total === 0 ? (
                        <Empty filtered={filtered} status={applied.status} />
                    ) : (
                        <Rows contents={contents.data} />
                    )}
                    <Pagination page={contents} />
                </section>
            ) : filled.length === 0 ? (
                <Empty filtered={filtered} status="" />
            ) : (
                <div>
                    {filled.map((group) => (
                        <FormSection key={group.status} title={group.label} about={`${group.count} konten`}>
                            <div className="flex flex-col items-start gap-2 *:w-full">
                                <Rows contents={group.contents} />
                                {group.count > group.contents.length && (
                                    <div>
                                        <ButtonLink
                                            variant="plain"
                                            href={listUrl({ ...applied, status: group.status })}
                                        >
                                            Lihat semua {group.count} konten
                                        </ButtonLink>
                                    </div>
                                )}
                            </div>
                        </FormSection>
                    ))}
                    {empty.length > 0 && (
                        <p className="border-t border-hair pt-6 text-muted">Masih kosong: {empty.join(', ')}.</p>
                    )}
                </div>
            )}
        </div>
    );
}

Index.layout = AppLayout;
