import { useForm } from '@inertiajs/react';
import { type FormEvent, type ReactNode, useEffect, useRef } from 'react';

import { Button } from '@/components/ui/button';
import { FieldError } from '@/components/ui/field-error';
import { TextArea } from '@/components/ui/text-area';
import { TextField } from '@/components/ui/text-field';
import { commissionPerOrder, formatNumber, formatRupiah, parseDecimal, parseWhole } from '@/lib/rupiah';

type MaterialSource = 'none' | 'sample' | 'purchased' | 'seller_footage';

export interface MaterialOption {
    value: MaterialSource;
    label: string;
}

export interface Product {
    id: number;
    name: string;
    category: string;
    url: string;
    shop_name: string | null;
    price_idr: number;
    commission_percent: string;
    rating: string | null;
    sold_count: number | null;
    facts: { colors: string[]; materials: string[]; sizes: string[]; features: string[]; size_chart: string | null };
    buyer_notes: string | null;
    material_source: MaterialSource;
    permission_note: string | null;
    archived_at: string | null;
}

interface Props {
    product?: Product;
    purchasePrice?: number | null;
    materialOptions: MaterialOption[];
}

const lists = [
    { key: 'colors', label: 'Warna' },
    { key: 'materials', label: 'Bahan kain' },
    { key: 'sizes', label: 'Ukuran' },
    { key: 'features', label: 'Fitur' },
] as const;

const explanations: Record<MaterialSource, string> = {
    none: 'Produk belum di tangan, jadi video manual belum bisa direkam.',
    sample: 'Penjual mengirim sampel gratis.',
    purchased: 'Anda membeli sendiri. Harga belinya dicatat sekali sebagai biaya.',
    seller_footage: 'Penjual memberi rekaman dan izin untuk memakainya.',
};

const toLines = (text: string) => [
    ...new Set(
        text
            .split('\n')
            .map((line) => line.trim())
            .filter(Boolean),
    ),
];

const optionalNumber = (value: number | string | null | undefined) => (value == null ? '' : formatNumber(value));

export function FormSection({ title, about, children }: { title: string; about: string; children: ReactNode }) {
    return (
        <section className="grid gap-x-10 gap-y-6 border-t border-hair py-10 lg:grid-cols-[17rem_minmax(0,44rem)]">
            <div className="flex flex-col gap-2">
                <h2 className="text-lead font-semibold">{title}</h2>
                <p className="max-w-[44ch] text-sm text-muted">{about}</p>
            </div>
            <div className="flex min-w-0 flex-col gap-6">{children}</div>
        </section>
    );
}

export function ProductForm({ product, purchasePrice, materialOptions }: Props) {
    const formRef = useRef<HTMLFormElement>(null);
    const { data, setData, transform, submit, processing, ...form } = useForm({
        name: product?.name ?? '',
        category: product?.category ?? '',
        url: product?.url ?? '',
        shop_name: product?.shop_name ?? '',
        price_idr: optionalNumber(product?.price_idr),
        commission_percent: optionalNumber(product?.commission_percent),
        rating: optionalNumber(product?.rating),
        sold_count: optionalNumber(product?.sold_count),
        colors: product?.facts.colors.join('\n') ?? '',
        materials: product?.facts.materials.join('\n') ?? '',
        sizes: product?.facts.sizes.join('\n') ?? '',
        features: product?.facts.features.join('\n') ?? '',
        size_chart: product?.facts.size_chart ?? '',
        buyer_notes: product?.buyer_notes ?? '',
        material_source: product?.material_source ?? 'none',
        permission_note: product?.permission_note ?? '',
        purchase_price_idr: optionalNumber(purchasePrice),
    });
    const errors: Record<string, string | undefined> = form.errors;
    const commission = commissionPerOrder(data.price_idr, data.commission_percent);

    useEffect(() => {
        formRef.current?.querySelector<HTMLElement>('[aria-invalid="true"]')?.focus();
    }, [form.errors]);

    const field = (key: Exclude<keyof typeof data, 'material_source'>) => ({
        id: key,
        value: data[key],
        error: errors[key],
        onChange: (event: { target: { value: string } }) => setData(key, event.target.value),
    });

    const listError = (key: string) => {
        const name = Object.keys(errors).find((error) => error.startsWith(`facts.${key}.`));
        return errors[`facts.${key}`] ?? (name && `Baris ${Number(name.split('.')[2]) + 1}: ${errors[name]}`);
    };

    transform(({ colors, materials, sizes, features, size_chart, ...rest }) => ({
        ...rest,
        price_idr: parseWhole(rest.price_idr),
        commission_percent: parseDecimal(rest.commission_percent),
        rating: parseDecimal(rest.rating),
        sold_count: parseWhole(rest.sold_count),
        // Text left in a field that is no longer shown must not fail the form...
        permission_note: rest.material_source === 'seller_footage' ? rest.permission_note : null,
        purchase_price_idr: rest.material_source === 'purchased' ? parseWhole(rest.purchase_price_idr) : null,
        facts: {
            colors: toLines(colors),
            materials: toLines(materials),
            sizes: toLines(sizes),
            features: toLines(features),
            size_chart,
        },
    }));

    const save = (event: FormEvent) => {
        event.preventDefault();
        submit(product ? 'put' : 'post', product ? `/products/${product.id}` : '/products', {
            preserveScroll: 'errors',
        });
    };

    return (
        <form ref={formRef} onSubmit={save} noValidate>
            <FormSection title="Produk" about="Salin dari halaman produk di TikTok Shop.">
                <TextField label="Nama" required maxLength={200} {...field('name')} />
                <div className="grid gap-6 md:grid-cols-2">
                    <TextField label="Kategori" hint="Contoh: Kaos" required maxLength={60} {...field('category')} />
                    <TextField label="Nama toko (opsional)" maxLength={120} {...field('shop_name')} />
                </div>
                <TextField
                    label="Tautan produk"
                    hint="Diawali https://. AFFIX hanya menyimpannya, tidak membukanya."
                    type="url"
                    required
                    maxLength={2048}
                    {...field('url')}
                />
                <div className="grid gap-6 md:grid-cols-2">
                    <TextField
                        label="Penilaian (opsional)"
                        hint="0 sampai 5. Contoh: 4,8"
                        inputMode="decimal"
                        {...field('rating')}
                    />
                    <TextField
                        label="Jumlah terjual (opsional)"
                        hint="Contoh: 12.000"
                        inputMode="numeric"
                        {...field('sold_count')}
                    />
                </div>
            </FormSection>

            <FormSection title="Harga dan komisi" about="Komisi dihitung dari harga jual dan dibulatkan ke bawah.">
                <div className="grid gap-6 md:grid-cols-2">
                    <TextField
                        label="Harga (Rp)"
                        hint="Contoh: 89.000"
                        inputMode="numeric"
                        required
                        {...field('price_idr')}
                    />
                    <TextField
                        label="Komisi (%)"
                        hint="Contoh: 7,25"
                        inputMode="decimal"
                        required
                        {...field('commission_percent')}
                    />
                </div>
                <div className="flex flex-col gap-1">
                    <p className="font-semibold">Komisi per order</p>
                    <output htmlFor="price_idr commission_percent" className="text-lead">
                        {commission === null ? 'Isi harga dan komisi' : formatRupiah(commission)}
                    </output>
                </div>
            </FormSection>

            <FormSection
                title="Fakta"
                about="Satu fakta per baris. Hanya fakta di sini yang boleh diklaim dalam video."
            >
                <div className="grid gap-6 md:grid-cols-2">
                    {lists.map(({ key, label }) => (
                        <TextArea
                            key={key}
                            label={`${label} (opsional)`}
                            {...field(key)}
                            error={listError(key)}
                            onBlur={() => setData(key, toLines(data[key]).join('\n'))}
                        />
                    ))}
                </div>
                <TextArea
                    label="Tabel ukuran (opsional)"
                    maxLength={5000}
                    {...field('size_chart')}
                    error={errors['facts.size_chart']}
                />
                <TextArea
                    label="Catatan pembeli (opsional)"
                    hint="Pujian dan keluhan yang sering muncul di ulasan."
                    maxLength={5000}
                    {...field('buyer_notes')}
                />
            </FormSection>

            <FormSection title="Bahan rekaman" about="Dari mana barang atau rekaman untuk videonya.">
                <fieldset aria-describedby="material_source-error" className="flex flex-col gap-1">
                    <legend className="sr-only">Sumber bahan</legend>
                    {materialOptions.map(({ value, label }) => (
                        <label key={value} className="flex min-h-11 cursor-pointer gap-4 py-2.5">
                            <input
                                type="radio"
                                name="material_source"
                                value={value}
                                checked={data.material_source === value}
                                aria-invalid={errors.material_source !== undefined}
                                onChange={() => setData('material_source', value)}
                                className="mt-0.5 size-5 shrink-0 accent-ink"
                            />
                            <span>
                                <span className="font-semibold">{label}</span>
                                <span className="block text-sm text-muted">{explanations[value]}</span>
                            </span>
                        </label>
                    ))}
                    <FieldError id="material_source-error">{errors.material_source}</FieldError>
                </fieldset>

                {data.material_source === 'none' && (
                    <div className="flex flex-col gap-2">
                        <p className="font-semibold">Tiga cara mendapat bahan</p>
                        <ul className="list-disc space-y-1 pl-5">
                            <li>Minta sampel gratis lewat TikTok Shop.</li>
                            <li>Beli satu, lalu catat harganya di sini.</li>
                            <li>Minta rekaman dan izin tertulis dari penjual.</li>
                        </ul>
                    </div>
                )}
                {data.material_source === 'purchased' && (
                    <TextField
                        label="Harga beli (Rp)"
                        hint="Termasuk ongkos kirim. Mengubahnya memperbaiki biaya yang sama."
                        inputMode="numeric"
                        required
                        {...field('purchase_price_idr')}
                    />
                )}
                {data.material_source === 'seller_footage' && (
                    <TextArea
                        label="Catatan izin"
                        hint="Siapa yang memberi izin, kapan, dan lewat mana."
                        required
                        maxLength={5000}
                        {...field('permission_note')}
                    />
                )}
                {purchasePrice != null && data.material_source !== 'purchased' && (
                    <p>
                        Harga beli {formatRupiah(purchasePrice)} tetap tercatat di biaya. Untuk memperbaikinya, pilih
                        Dibeli lagi.
                    </p>
                )}
            </FormSection>

            <div className="border-t border-hair py-10 lg:pl-[19.5rem]">
                <Button type="submit" disabled={processing}>
                    {processing ? 'Menyimpan…' : 'Simpan produk'}
                </Button>
            </div>
        </form>
    );
}
