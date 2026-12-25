import { Form, Head, useForm } from '@inertiajs/react';
import IconExternalLink from '@tabler/icons-react/icons/IconExternalLink';
import { type ChangeEvent, useRef, useState } from 'react';

import { type MaterialOption, type Product, ProductForm } from '@/components/products/product-form';
import { Button } from '@/components/ui/button';
import { ConfirmDialog } from '@/components/ui/confirm-dialog';
import { FieldError } from '@/components/ui/field-error';
import { FormSection } from '@/components/ui/form-section';
import { PageHeader } from '@/components/ui/page-header';
import { AppLayout } from '@/layouts/app-layout';

interface Photo {
    id: number;
    original_name: string;
}

interface Props {
    product: Product;
    purchase_price_idr: number | null;
    photos: Photo[];
    has_contents: boolean;
    material_options: MaterialOption[];
}

const MAX_PHOTOS = 8;
const MAX_BYTES = 10 * 1024 * 1024;
const PHOTO_TYPES = ['image/jpeg', 'image/png', 'image/webp'];

function findProblems(files: File[], room: number) {
    const problems = files.flatMap((file) => {
        if (!PHOTO_TYPES.includes(file.type)) {
            return `${file.name}: bukan JPG, PNG, atau WebP.`;
        }
        return file.size > MAX_BYTES ? `${file.name}: lebih dari 10 MB.` : [];
    });
    if (files.length > room) {
        problems.push(`Anda memilih ${files.length} foto, sisa tempat ${room}.`);
    }
    return problems;
}

function Photos({ productId, photos }: { productId: number; photos: Photo[] }) {
    const countRef = useRef<HTMLParagraphElement>(null);
    const [problems, setProblems] = useState<string[]>([]);
    const { transform, post, processing, progress } = useForm<{ photos: File[] }>({ photos: [] });
    const room = MAX_PHOTOS - photos.length;

    const upload = (event: ChangeEvent<HTMLInputElement>) => {
        const files = [...(event.target.files ?? [])];
        // Without this, choosing the same file again would not count as a change...
        event.target.value = '';

        const found = findProblems(files, room);
        setProblems(found);
        if (files.length === 0 || found.length > 0) {
            return;
        }

        transform(() => ({ photos: files }));
        post(`/products/${productId}/photos`, {
            preserveScroll: true,
            // Saving or archiving during an upload stops it...
            onCancel: () => setProblems(['Unggahan terhenti. Pilih lagi foto yang belum masuk.']),
            onError: (errors) =>
                setProblems(
                    Object.entries(errors).map(([field, message]) => {
                        const file = files[Number(field.split('.')[1])];
                        return file ? `${file.name}: ${message}` : message;
                    }),
                ),
        });
    };

    return (
        <FormSection title="Foto" about="JPG, PNG, atau WebP, maksimal 10 MB per foto.">
            <p ref={countRef} tabIndex={-1} className="font-semibold outline-none">
                {photos.length} dari {MAX_PHOTOS} foto
            </p>
            {photos.length > 0 && (
                <ul className="grid grid-cols-2 gap-x-4 gap-y-5 md:grid-cols-4">
                    {photos.map((photo) => (
                        <li key={photo.id} className="flex min-w-0 flex-col items-start gap-1">
                            <img
                                src={`/product-photos/${photo.id}`}
                                alt={photo.original_name}
                                loading="lazy"
                                className="aspect-3/4 w-full rounded-control bg-sheet object-cover"
                            />
                            <ConfirmDialog
                                action={`/product-photos/${photo.id}`}
                                trigger={
                                    <>
                                        Hapus<span className="sr-only"> foto {photo.original_name}</span>
                                    </>
                                }
                                title="Hapus foto ini?"
                                confirm="Hapus foto"
                                onDeleted={() => countRef.current?.focus()}
                            >
                                {photo.original_name} dihapus dari komputer Anda dan tidak bisa dikembalikan.
                            </ConfirmDialog>
                        </li>
                    ))}
                </ul>
            )}
            {room > 0 && (
                <label
                    aria-disabled={processing}
                    className="flex min-h-14 cursor-pointer items-center self-start rounded-control border border-muted px-6 font-semibold has-focus-visible:outline-3 has-focus-visible:outline-offset-4 has-focus-visible:outline-ink aria-disabled:cursor-progress aria-disabled:opacity-60"
                >
                    <input
                        type="file"
                        multiple
                        accept={PHOTO_TYPES.join()}
                        disabled={processing}
                        aria-describedby="photos-error"
                        onChange={upload}
                        className="sr-only"
                    />
                    {processing ? `Mengunggah… ${progress?.percentage ?? 0}%` : 'Pilih foto'}
                </label>
            )}
            <div id="photos-error" className="flex flex-col gap-2 empty:hidden">
                {problems.map((problem) => (
                    <FieldError key={problem}>{problem}</FieldError>
                ))}
            </div>
        </FormSection>
    );
}

export default function Edit({ product, purchase_price_idr, photos, has_contents, material_options }: Props) {
    const archived = product.archived_at !== null;

    return (
        <div data-solid-bar className="flex flex-col gap-10 px-5 pt-20 md:px-10 md:pt-32">
            <Head title={product.name} />

            <div className="flex flex-col items-start gap-3 wrap-anywhere">
                <PageHeader title="Ubah produk">{product.name}</PageHeader>
                {archived && <p className="font-semibold">Produk ini ada di arsip.</p>}
                <a
                    href={product.url}
                    target="_blank"
                    rel="noopener noreferrer"
                    className="flex min-h-11 items-center gap-2 font-semibold underline underline-offset-8"
                >
                    Buka halaman produk
                    <IconExternalLink aria-hidden="true" className="size-5" />
                    <span className="sr-only">(tab baru)</span>
                </a>
            </div>

            <div>
                <Photos productId={product.id} photos={photos} />
                <ProductForm product={product} purchasePrice={purchase_price_idr} materialOptions={material_options} />
                <FormSection
                    title="Arsip dan hapus"
                    about="Produk di arsip tidak muncul di daftar aktif. Datanya tetap tersimpan."
                >
                    <div className="flex flex-wrap items-center gap-x-8 gap-y-2">
                        <Form action={`/products/${product.id}/archive`} method={archived ? 'delete' : 'post'}>
                            {({ processing }) => (
                                <Button variant="plain" type="submit" disabled={processing}>
                                    {archived ? 'Kembalikan ke daftar' : 'Arsipkan produk'}
                                </Button>
                            )}
                        </Form>
                        {!has_contents && (
                            <ConfirmDialog
                                action={`/products/${product.id}`}
                                trigger="Hapus produk"
                                title="Hapus produk ini?"
                                confirm="Hapus produk"
                            >
                                {product.name} dan semua fotonya dihapus dan tidak bisa dikembalikan. Biaya yang sudah
                                tercatat tetap ada.
                            </ConfirmDialog>
                        )}
                    </div>
                    {has_contents && <p>Produk ini sudah punya konten, jadi hanya bisa diarsipkan.</p>}
                </FormSection>
            </div>
        </div>
    );
}

Edit.layout = AppLayout;
