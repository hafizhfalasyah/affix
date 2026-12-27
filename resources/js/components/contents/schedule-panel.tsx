import { useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Button } from '@/components/ui/button';
import { CopyButton } from '@/components/ui/copy-button';
import { ExternalLink } from '@/components/ui/external-link';
import { FormSection } from '@/components/ui/form-section';
import { TextField } from '@/components/ui/text-field';
import { formatDateTime, toWibInput } from '@/lib/date';

interface Props {
    contentId: number;
    productName: string;
    plannedAt: string;
    caption?: string;
    onPublished: () => void;
}

function Publish({ contentId, plannedAt, onPublished }: Pick<Props, 'contentId' | 'plannedAt' | 'onPublished'>) {
    const { data, setData, post, processing, errors } = useForm({
        tiktok_url: '',
        published_at: toWibInput(plannedAt),
    });

    const publish = (event: FormEvent<HTMLFormElement>) => {
        event.preventDefault();
        const form = event.currentTarget;
        post(`/contents/${contentId}/publication`, {
            preserveScroll: 'errors',
            onSuccess: onPublished,
            onError: (refused) =>
                form.querySelector<HTMLElement>(refused.tiktok_url ? '#tiktok_url' : '#published_at')?.focus(),
        });
    };

    return (
        <form onSubmit={publish} noValidate className="flex flex-col gap-6">
            <TextField
                id="tiktok_url"
                type="url"
                label="Tautan video"
                hint="Buka videonya di browser, lalu salin alamatnya. Contoh: https://www.tiktok.com/@nama/video/123"
                required
                maxLength={2048}
                autoComplete="off"
                value={data.tiktok_url}
                error={errors.tiktok_url}
                onChange={(event) => setData('tiktok_url', event.target.value)}
            />
            <TextField
                id="published_at"
                type="datetime-local"
                label="Waktu tayang sebenarnya (WIB)"
                hint="Diisi dari rencana. Ubah kalau videonya tayang di waktu lain."
                required
                value={data.published_at}
                error={errors.published_at}
                onChange={(event) => setData('published_at', event.target.value)}
            />
            <div className="flex flex-col items-start gap-3">
                <p>Periksa dulu tautan dan waktunya. Keduanya tidak bisa diubah setelah disimpan.</p>
                <Button type="submit" disabled={processing}>
                    {processing ? 'Menyimpan…' : 'Simpan tautan'}
                </Button>
            </div>
        </form>
    );
}

export function SchedulePanel({ contentId, productName, plannedAt, caption, onPublished }: Props) {
    return (
        <>
            <FormSection title="Jadwalkan di TikTok Studio" about="AFFIX tidak mengunggah ke TikTok. Lakukan sendiri.">
                <p className="text-lead font-semibold">Rencana tayang {formatDateTime(plannedAt)}</p>
                <ol className="list-decimal space-y-3 pl-6 wrap-anywhere">
                    <li>Buka TikTok Studio di komputer, lalu unggah video finalnya.</li>
                    <li>Tempel caption dari brief.</li>
                    <li>Pasang produk ini di keranjang: {productName}.</li>
                    <li>Pilih jadwal {formatDateTime(plannedAt)}, lalu simpan di TikTok Studio.</li>
                    <li>Setelah videonya tayang, tempel tautannya di bawah.</li>
                </ol>
                <div className="flex flex-wrap items-start gap-x-8 gap-y-2">
                    {caption && <CopyButton label="Caption" text={caption} />}
                    <ExternalLink href="https://www.tiktok.com/tiktokstudio/upload">Buka TikTok Studio</ExternalLink>
                </div>
            </FormSection>
            <FormSection title="Tautan video" about="Isi setelah videonya tayang. Status konten menjadi Tayang.">
                <Publish contentId={contentId} plannedAt={plannedAt} onPublished={onPublished} />
            </FormSection>
        </>
    );
}
