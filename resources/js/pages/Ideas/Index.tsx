import { Head, Link, useForm } from '@inertiajs/react';
import { type FormEvent, useRef } from 'react';

import { type AiRequest, AiRequestStatus } from '@/components/ai/ai-request-status';
import { Button, ButtonLink } from '@/components/ui/button';
import { FilterLinks } from '@/components/ui/filter-links';
import { FormSection } from '@/components/ui/form-section';
import { PageHeader } from '@/components/ui/page-header';
import { type Paginated, Pagination } from '@/components/ui/pagination';
import { SelectField } from '@/components/ui/select-field';
import { AppLayout } from '@/layouts/app-layout';
import type { ProductOption } from '@/types/product-option';

interface IdeaRow {
    id: number;
    title: string;
    angle: string;
    score: number;
    product_name: string;
    format_label: string;
    hook_type_label: string;
    similar_title: string | null;
}

interface Props {
    ideas: Paginated<IdeaRow>;
    rejected: boolean;
    product_options: ProductOption[];
    product: ProductOption | null;
    ai_request: AiRequest | null;
    ai_request_product: ProductOption | null;
}

interface GenerateProps {
    products: ProductOption[];
    selected: ProductOption | null;
    pendingProductId?: number;
}

const listUrl = (product: ProductOption | null, rejected: boolean) => {
    const query = new URLSearchParams();
    if (product) {
        query.set('product', String(product.id));
    }
    if (rejected) {
        query.set('rejected', 'true');
    }
    return query.size > 0 ? `/ideas?${query}` : '/ideas';
};

function Generate({ products, selected, pendingProductId }: GenerateProps) {
    const selectRef = useRef<HTMLDivElement>(null);
    const only = products.length === 1 ? products[0] : null;
    const { data, setData, post, processing, errors } = useForm({
        product_id: (selected ?? only)?.id.toString() ?? '',
    });
    const running = processing || (pendingProductId !== undefined && data.product_id === String(pendingProductId));

    const generate = (event: FormEvent) => {
        event.preventDefault();
        post('/ideas', {
            preserveScroll: true,
            onError: () => selectRef.current?.querySelector('select')?.focus(),
        });
    };

    return (
        <form onSubmit={generate} noValidate className="flex flex-col items-start gap-6">
            <div ref={selectRef} className="w-full">
                <SelectField
                    id="product_id"
                    label="Produk"
                    required
                    value={data.product_id}
                    error={errors.product_id}
                    onChange={(event) => setData('product_id', event.target.value)}
                >
                    <option value="">Pilih produk</option>
                    {products.map(({ id, name }) => (
                        <option key={id} value={id}>
                            {name}
                        </option>
                    ))}
                </SelectField>
            </div>
            <div className="flex flex-wrap items-center gap-x-8 gap-y-2">
                <Button type="submit" disabled={running}>
                    {running ? 'Membuat…' : 'Buat 5 ide'}
                </Button>
                {data.product_id !== '' && data.product_id !== selected?.id.toString() && (
                    <ButtonLink variant="plain" href={`/ideas?product=${data.product_id}`}>
                        Lihat ide produk ini
                    </ButtonLink>
                )}
            </div>
        </form>
    );
}

function Row({ idea }: { idea: IdeaRow }) {
    const details = [
        { label: 'Skor', value: `${idea.score} dari 100` },
        { label: 'Produk', value: idea.product_name },
        { label: 'Format', value: idea.format_label },
        { label: 'Hook', value: idea.hook_type_label },
    ];

    return (
        <li className="group relative grid gap-x-8 gap-y-3 border-t border-hair py-5 lg:grid-cols-[minmax(0,5fr)_minmax(0,7fr)]">
            <div className="flex min-w-0 flex-col gap-1 wrap-anywhere">
                <h2 className="text-lead font-semibold">
                    <Link
                        href={`/contents/${idea.id}`}
                        className="underline-offset-4 group-hover:underline after:absolute after:inset-0"
                    >
                        {idea.title}
                    </Link>
                </h2>
                <p>{idea.angle}</p>
                {idea.similar_title && <p className="text-sm text-muted">Mirip dengan “{idea.similar_title}”</p>}
            </div>
            <dl className="grid gap-x-8 gap-y-2 md:grid-cols-4">
                {details.map(({ label, value }) => (
                    <div key={label} className="flex min-w-0 justify-between gap-x-4 md:flex-col md:justify-start">
                        <dt className="shrink-0 text-sm text-muted">{label}</dt>
                        <dd className="line-clamp-2 font-semibold wrap-anywhere max-md:text-right">{value}</dd>
                    </div>
                ))}
            </dl>
        </li>
    );
}

export default function Index({ ideas, rejected, product_options, product, ai_request, ai_request_product }: Props) {
    const pendingProductId = ai_request?.status === 'pending' ? ai_request_product?.id : undefined;

    return (
        <div data-solid-bar className="flex flex-col gap-10 px-5 pt-20 pb-20 md:px-10 md:pt-32">
            <Head title="Ide" />

            <PageHeader title="Ide">Lima ide per produk, urut skor.</PageHeader>

            {product_options.length === 0 ? (
                <div className="flex flex-col items-start gap-6 border-t border-hair py-10">
                    <p className="max-w-[44ch] text-lead">
                        Belum ada produk aktif. Ide dibuat dari fakta produk, jadi tambahkan satu produk dulu.
                    </p>
                    <ButtonLink href="/products/create">Tambah produk</ButtonLink>
                </div>
            ) : (
                <div>
                    <FormSection
                        title="Buat ide"
                        about="AI memakai fakta produk, catatan riset, dan pelajaran dari video sebelumnya."
                    >
                        <Generate products={product_options} selected={product} pendingProductId={pendingProductId} />
                        <div className="flex flex-col gap-2">
                            <h3 className="text-sm text-muted wrap-anywhere">
                                Permintaan terakhir{ai_request_product && ` untuk ${ai_request_product.name}`}
                            </h3>
                            <AiRequestStatus request={ai_request} />
                        </div>
                    </FormSection>

                    <section aria-labelledby="daftar-ide" className="flex flex-col gap-4 border-t border-hair pt-10">
                        <div className="flex flex-wrap items-center justify-between gap-x-8 gap-y-1">
                            <h2 id="daftar-ide" className="text-lead font-semibold wrap-anywhere">
                                {product ? `Ide untuk ${product.name}` : 'Semua ide'}
                            </h2>
                            {product && (
                                <ButtonLink variant="plain" href={listUrl(null, rejected)}>
                                    Semua produk
                                </ButtonLink>
                            )}
                        </div>
                        <FilterLinks
                            label="Saring ide"
                            links={[
                                { label: 'Menunggu', href: listUrl(product, false), current: !rejected },
                                { label: 'Ditolak', href: listUrl(product, true), current: rejected },
                            ]}
                        />
                        {ideas.total === 0 ? (
                            <p className="max-w-[44ch] border-t border-hair py-10 text-lead">
                                {rejected
                                    ? 'Belum ada ide yang ditolak.'
                                    : 'Belum ada ide yang menunggu. Pilih produk di atas, lalu buat 5 ide.'}
                            </p>
                        ) : (
                            <ul>
                                {ideas.data.map((idea) => (
                                    <Row key={idea.id} idea={idea} />
                                ))}
                            </ul>
                        )}
                        <Pagination page={ideas} />
                    </section>
                </div>
            )}
        </div>
    );
}

Index.layout = AppLayout;
