import { useForm } from '@inertiajs/react';
import { type FormEvent, useEffect, useRef } from 'react';

import { Button } from '@/components/ui/button';
import { FormSection } from '@/components/ui/form-section';
import { SelectField } from '@/components/ui/select-field';
import { TextArea } from '@/components/ui/text-area';
import { TextField } from '@/components/ui/text-field';
import type { ProductOption } from '@/types/product-option';

export interface TrendReference {
    id: number;
    url: string;
    hook_note: string;
    format_note: string;
    why_it_works: string;
    product_id: number | null;
}

interface Props {
    reference?: TrendReference;
    productOptions: ProductOption[];
}

export function TrendReferenceForm({ reference, productOptions }: Props) {
    const formRef = useRef<HTMLFormElement>(null);
    const { data, setData, submit, processing, errors } = useForm({
        url: reference?.url ?? '',
        hook_note: reference?.hook_note ?? '',
        format_note: reference?.format_note ?? '',
        why_it_works: reference?.why_it_works ?? '',
        product_id: reference?.product_id?.toString() ?? '',
    });

    useEffect(() => {
        formRef.current?.querySelector<HTMLElement>('[aria-invalid="true"]')?.focus();
    }, [errors]);

    const field = (key: keyof typeof data) => ({
        id: key,
        value: data[key],
        error: errors[key],
        onChange: (event: { target: { value: string } }) => setData(key, event.target.value),
    });

    const save = (event: FormEvent) => {
        event.preventDefault();
        submit(reference ? 'put' : 'post', reference ? `/trend-references/${reference.id}` : '/trend-references', {
            preserveScroll: 'errors',
        });
    };

    return (
        <form ref={formRef} onSubmit={save} noValidate>
            <FormSection title="Video" about="Cari di TikTok atau TikTok Creative Center, lalu salin tautannya.">
                <TextField
                    label="Tautan video"
                    hint="Diawali https://. AFFIX hanya menyimpannya, tidak membukanya."
                    type="url"
                    required
                    maxLength={2048}
                    {...field('url')}
                />
                <SelectField
                    label="Produk (opsional)"
                    hint="Tanpa produk, catatan ini bisa dipakai untuk semua produk."
                    {...field('product_id')}
                >
                    <option value="">Semua produk</option>
                    {productOptions.map(({ id, name }) => (
                        <option key={id} value={id}>
                            {name}
                        </option>
                    ))}
                </SelectField>
            </FormSection>

            <FormSection title="Polanya" about="AI meniru pola ini saat membuat ide, bukan menyalin videonya.">
                <TextArea
                    label="Hook"
                    hint="Yang terlihat atau terdengar dalam 3 detik pertama."
                    required
                    maxLength={1000}
                    {...field('hook_note')}
                />
                <TextArea
                    label="Format"
                    hint="Urutan videonya. Contoh: tiga tes berurutan, lalu harga."
                    required
                    maxLength={1000}
                    {...field('format_note')}
                />
                <TextArea
                    label="Alasan berhasil"
                    hint="Menurut Anda, kenapa orang menonton atau membeli."
                    required
                    maxLength={1000}
                    {...field('why_it_works')}
                />
            </FormSection>

            <div className="border-t border-hair py-10 lg:pl-[19.5rem]">
                <Button type="submit" disabled={processing}>
                    {processing ? 'Menyimpan…' : 'Simpan catatan'}
                </Button>
            </div>
        </form>
    );
}
