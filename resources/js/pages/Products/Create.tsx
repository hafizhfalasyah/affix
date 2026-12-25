import { Head } from '@inertiajs/react';

import { type MaterialOption, ProductForm } from '@/components/products/product-form';
import { PageHeader } from '@/components/ui/page-header';
import { AppLayout } from '@/layouts/app-layout';

export default function Create({ material_options }: { material_options: MaterialOption[] }) {
    return (
        <div data-solid-bar className="flex flex-col gap-10 px-5 pt-20 md:px-10 md:pt-32">
            <Head title="Tambah produk" />

            <PageHeader title="Tambah produk">Foto ditambahkan setelah produk disimpan.</PageHeader>
            <ProductForm materialOptions={material_options} />
        </div>
    );
}

Create.layout = AppLayout;
