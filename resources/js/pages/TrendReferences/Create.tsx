import { Head } from '@inertiajs/react';

import { TrendReferenceForm } from '@/components/trend-references/trend-reference-form';
import { PageHeader } from '@/components/ui/page-header';
import { AppLayout } from '@/layouts/app-layout';
import type { ProductOption } from '@/types/product-option';

export default function Create({ product_options }: { product_options: ProductOption[] }) {
    return (
        <div data-solid-bar className="flex flex-col gap-10 px-5 pt-20 md:px-10 md:pt-32">
            <Head title="Tambah catatan" />

            <PageHeader title="Tambah catatan">Satu video ramai, dan pola yang bisa ditiru.</PageHeader>
            <TrendReferenceForm productOptions={product_options} />
        </div>
    );
}

Create.layout = AppLayout;
