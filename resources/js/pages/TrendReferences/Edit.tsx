import { Head } from '@inertiajs/react';

import { type TrendReference, TrendReferenceForm } from '@/components/trend-references/trend-reference-form';
import { ConfirmDialog } from '@/components/ui/confirm-dialog';
import { ExternalLink } from '@/components/ui/external-link';
import { FormSection } from '@/components/ui/form-section';
import { PageHeader } from '@/components/ui/page-header';
import { AppLayout } from '@/layouts/app-layout';
import type { ProductOption } from '@/types/product-option';

interface Props {
    reference: TrendReference;
    product_options: ProductOption[];
}

export default function Edit({ reference, product_options }: Props) {
    return (
        <div data-solid-bar className="flex flex-col gap-10 px-5 pt-20 md:px-10 md:pt-32">
            <Head title="Ubah catatan" />

            <div className="flex flex-col items-start gap-3">
                <PageHeader title="Ubah catatan">Satu video ramai, dan pola yang bisa ditiru.</PageHeader>
                <ExternalLink href={reference.url}>Buka video</ExternalLink>
            </div>

            <div>
                <TrendReferenceForm reference={reference} productOptions={product_options} />
                <FormSection title="Hapus" about="Ide yang sudah dibuat dari catatan ini tetap ada.">
                    <div>
                        <ConfirmDialog
                            action={`/trend-references/${reference.id}`}
                            trigger="Hapus catatan"
                            title="Hapus catatan ini?"
                            confirm="Hapus catatan"
                        >
                            Tautan dan isi catatan ini dihapus dan tidak bisa dikembalikan.
                        </ConfirmDialog>
                    </div>
                </FormSection>
            </div>
        </div>
    );
}

Edit.layout = AppLayout;
