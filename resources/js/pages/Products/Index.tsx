import { Head, Link } from '@inertiajs/react';
import IconPhotoOff from '@tabler/icons-react/icons/IconPhotoOff';

import { ButtonLink } from '@/components/ui/button';
import { FilterLinks } from '@/components/ui/filter-links';
import { PageHeader } from '@/components/ui/page-header';
import { type Paginated, Pagination } from '@/components/ui/pagination';
import { AppLayout } from '@/layouts/app-layout';
import { formatNumber, formatRupiah } from '@/lib/rupiah';

interface ProductRow {
    id: number;
    name: string;
    category: string;
    price_idr: number;
    commission_percent: string;
    commission_idr: number;
    material_label: string;
    photo_id: number | null;
}

interface Props {
    products: Paginated<ProductRow>;
    archived: boolean;
}

function Row({ product }: { product: ProductRow }) {
    const details = [
        { label: 'Harga', value: formatRupiah(product.price_idr) },
        {
            label: 'Komisi per order',
            value: `${formatRupiah(product.commission_idr)} (${formatNumber(product.commission_percent)}%)`,
        },
        { label: 'Bahan', value: product.material_label },
    ];

    return (
        <li className="group relative grid grid-cols-[4.5rem_minmax(0,1fr)] gap-x-5 gap-y-3 border-t border-hair py-5 md:gap-x-8 lg:grid-cols-[4.5rem_minmax(0,5fr)_minmax(0,7fr)] lg:items-center">
            {product.photo_id === null ? (
                <span className="flex h-24 items-center justify-center rounded-control border border-hair text-muted">
                    <IconPhotoOff aria-hidden="true" className="size-6" />
                    <span className="sr-only">Belum ada foto</span>
                </span>
            ) : (
                <img
                    src={`/product-photos/${product.photo_id}`}
                    alt=""
                    loading="lazy"
                    className="h-24 w-full rounded-control bg-sheet object-cover"
                />
            )}
            <div className="flex min-w-0 flex-col gap-1">
                <h2 className="line-clamp-2 text-lead font-semibold wrap-anywhere">
                    <Link
                        href={`/products/${product.id}/edit`}
                        className="underline-offset-4 group-hover:underline after:absolute after:inset-0"
                    >
                        {product.name}
                    </Link>
                </h2>
                <p className="text-sm text-muted wrap-anywhere">{product.category}</p>
            </div>
            <dl className="col-span-full grid gap-x-8 gap-y-2 md:col-span-1 md:col-start-2 md:grid-cols-3 lg:col-start-3">
                {details.map(({ label, value }) => (
                    <div key={label} className="flex flex-wrap justify-between gap-x-4 md:flex-col">
                        <dt className="text-sm text-muted">{label}</dt>
                        <dd className="font-semibold">{value}</dd>
                    </div>
                ))}
            </dl>
        </li>
    );
}

export default function Index({ products, archived }: Props) {
    return (
        <div data-solid-bar className="flex flex-col gap-10 px-5 pt-20 pb-20 md:px-10 md:pt-32">
            <Head title="Produk" />

            <div className="flex flex-wrap items-end justify-between gap-x-10 gap-y-6">
                <PageHeader title="Produk">Fakta, foto, dan komisi tiap produk.</PageHeader>
                {products.total > 0 && <ButtonLink href="/products/create">Tambah produk</ButtonLink>}
            </div>

            <div className="flex flex-col gap-4">
                <FilterLinks
                    label="Saring produk"
                    links={[
                        { label: 'Aktif', href: '/products', current: !archived },
                        { label: 'Arsip', href: '/products?archived=true', current: archived },
                    ]}
                />

                {products.total === 0 ? (
                    <div className="flex flex-col items-start gap-6 border-t border-hair py-10">
                        <p className="max-w-[44ch] text-lead">
                            {archived
                                ? 'Arsip masih kosong. Produk yang Anda arsipkan muncul di sini.'
                                : 'Belum ada produk aktif. Mulai dari satu produk yang ingin Anda promosikan.'}
                        </p>
                        {!archived && <ButtonLink href="/products/create">Tambah produk</ButtonLink>}
                    </div>
                ) : (
                    <ul>
                        {products.data.map((product) => (
                            <Row key={product.id} product={product} />
                        ))}
                    </ul>
                )}

                <Pagination page={products} />
            </div>
        </div>
    );
}

Index.layout = AppLayout;
