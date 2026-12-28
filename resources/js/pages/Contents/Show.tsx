import { Head, Link, usePage } from '@inertiajs/react';
import { useEffect, useRef } from 'react';

import type { AiRequest } from '@/components/ai/ai-request-status';
import { BriefPanel, type BriefPanelProps } from '@/components/briefs/brief-panel';
import type { Brief } from '@/components/briefs/brief-view';
import { FinalVideo, type Video } from '@/components/contents/final-video';
import { ReasonForm } from '@/components/contents/reason-form';
import { type Check, ReviewPanel } from '@/components/contents/review-panel';
import { SchedulePanel } from '@/components/contents/schedule-panel';
import { Act, ChangeMode, type ModeOption, Reopen, Select } from '@/components/contents/status-actions';
import { type StatusChange, StatusHistory } from '@/components/contents/status-history';
import { ButtonLink } from '@/components/ui/button';
import { ExternalLink } from '@/components/ui/external-link';
import { FieldError } from '@/components/ui/field-error';
import { FormSection } from '@/components/ui/form-section';
import { PageHeader } from '@/components/ui/page-header';
import { AppLayout } from '@/layouts/app-layout';
import { formatDateTime } from '@/lib/date';
import { formatNumber, formatRupiah } from '@/lib/rupiah';

interface Content {
    id: number;
    title: string;
    angle: string;
    rationale: string;
    objective_label: string;
    format_label: string;
    hook_type_label: string;
    status: string;
    status_label: string;
    mode_label: string | null;
    score: number;
    product_id: number;
    product_name: string;
    planned_at: string | null;
    published_at: string | null;
    tiktok_url: string | null;
}

interface Breakdown {
    commission: number;
    demand: number;
    material: number;
    visual: number;
    visual_reason: string;
}

interface Basis {
    commission_idr: number;
    sold_count: number | null;
    rating: string | null;
    material_label: string;
}

interface AvailableAction {
    action: string;
    locked_reason: string | null;
}

interface Version {
    id: number;
    version: number;
    source_label: string;
    created_at: string;
    is_active: boolean;
}

interface Props {
    content: Content;
    breakdown: Breakdown;
    basis: Basis | null;
    similar_to: { id: number; title: string } | null;
    actions: AvailableAction[];
    mode_options: ModeOption[];
    brief: Brief | null;
    versions: Version[];
    video: Video | null;
    checks: Check[];
    suggested_slot: string | null;
    history: StatusChange[];
    can_change_brief: boolean;
    material_warning: string | null;
    draft_problems: BriefPanelProps['draftProblems'];
    brief_request: AiRequest | null;
    telegram: BriefPanelProps['telegram'];
    delivery: BriefPanelProps['delivery'];
}

const textLink = 'font-semibold underline underline-offset-4 wrap-anywhere';

function Plan({ content, similar }: { content: Content; similar: Props['similar_to'] }) {
    const details = [
        { label: 'Tujuan', value: content.objective_label },
        { label: 'Format', value: content.format_label },
        { label: 'Hook', value: content.hook_type_label },
        ...(content.mode_label ? [{ label: 'Mode', value: content.mode_label }] : []),
    ];

    return (
        <FormSection title="Rencana" about="Usulan AI dari fakta produk dan catatan riset.">
            <p className="wrap-anywhere">{content.rationale}</p>
            <dl className="grid gap-x-8 gap-y-3 md:grid-cols-2">
                {details.map(({ label, value }) => (
                    <div key={label}>
                        <dt className="text-sm text-muted">{label}</dt>
                        <dd className="font-semibold">{value}</dd>
                    </div>
                ))}
            </dl>
            <p>
                Produk:{' '}
                <Link href={`/products/${content.product_id}/edit`} className={textLink}>
                    {content.product_name}
                </Link>
            </p>
            {similar && (
                <p>
                    Mirip dengan{' '}
                    <Link href={`/contents/${similar.id}`} className={textLink}>
                        {similar.title}
                    </Link>
                </p>
            )}
        </FormSection>
    );
}

function Score({ total, breakdown, basis }: { total: number; breakdown: Breakdown; basis: Basis | null }) {
    const demand = basis && [
        basis.sold_count === null ? 'Belum diisi' : `${formatNumber(basis.sold_count)} terjual`,
        basis.rating === null ? 'penilaian belum diisi' : `penilaian ${formatNumber(basis.rating)}`,
    ];
    const parts = [
        {
            label: 'Komisi per order',
            points: breakdown.commission,
            reason: basis && formatRupiah(basis.commission_idr),
        },
        { label: 'Jumlah terjual', points: breakdown.demand, reason: demand?.join(', ') },
        { label: 'Bahan rekaman', points: breakdown.material, reason: basis?.material_label },
        { label: 'Kekuatan visual, dinilai AI', points: breakdown.visual, reason: breakdown.visual_reason },
    ];

    return (
        <FormSection
            title="Skor"
            about={
                basis
                    ? 'Perkiraan awal, bukan jaminan. Penilaian produk yang rendah mengurangi poin jumlah terjual.'
                    : 'Skor ini tetap seperti saat idenya dipilih, walaupun data produk berubah.'
            }
        >
            <p className="text-lead font-semibold">{total} dari 100</p>
            <dl>
                {parts.map(({ label, points, reason }) => (
                    <div
                        key={label}
                        className="grid grid-cols-[minmax(0,1fr)_auto] gap-x-6 gap-y-1 border-t border-hair py-4"
                    >
                        <dt className="font-semibold">{label}</dt>
                        <dd className="font-semibold">{points} dari 25</dd>
                        {reason && <dd className="col-span-full text-muted wrap-anywhere">{reason}</dd>}
                    </div>
                ))}
            </dl>
        </FormSection>
    );
}

function Versions({ versions }: { versions: Version[] }) {
    return (
        <FormSection
            title="Versi brief"
            about="Paling banyak 20 versi terbaru. Versi lama bisa dibuka dan dipakai lagi."
        >
            <ul>
                {versions.map(({ id, version, source_label, created_at, is_active }) => (
                    <li key={id} className="flex flex-wrap items-baseline gap-x-6 border-t border-hair py-2">
                        <Link href={`/briefs/${id}`} className={`${textLink} flex min-h-11 items-center`}>
                            Versi {version}
                        </Link>
                        <span>
                            {source_label}
                            {is_active && ', dipakai sekarang'}
                        </span>
                        <span className="text-sm text-muted">{formatDateTime(created_at)}</span>
                    </li>
                ))}
            </ul>
        </FormSection>
    );
}

export default function Show({
    content,
    breakdown,
    basis,
    similar_to,
    actions,
    mode_options,
    brief,
    versions,
    video,
    checks,
    suggested_slot,
    history,
    can_change_brief,
    material_warning,
    draft_problems,
    brief_request,
    telegram,
    delivery,
}: Props) {
    const statusRef = useRef<HTMLParagraphElement>(null);
    const { errors } = usePage().props;
    const find = (name: string) => actions.find(({ action }) => action === name);
    const selectAction = find('select');
    const produce = find('start_production');
    const submit = find('submit_for_review');
    const otherMode = mode_options.find(({ label }) => label !== content.mode_label);
    const isIdea = ['idea', 'rejected'].includes(content.status);
    const url = `/contents/${content.id}`;

    // The form that was submitted disappears with the old status...
    const focusStatus = () => statusRef.current?.focus();

    useEffect(() => {
        if (errors.status) {
            statusRef.current?.focus();
        }
    }, [errors]);

    return (
        <div data-solid-bar className="flex flex-col gap-10 px-5 pt-20 pb-20 md:px-10 md:pt-32">
            <Head title={content.title} />

            <div className="flex flex-col items-start gap-3 wrap-anywhere">
                <PageHeader title={content.title}>{content.angle}</PageHeader>
                <p ref={statusRef} tabIndex={-1} className="font-semibold outline-none">
                    Status: {content.status_label}
                </p>
                <FieldError>{errors.status}</FieldError>
                <ButtonLink variant="plain" href={isIdea ? '/ideas' : '/contents'}>
                    {isIdea ? 'Lihat semua ide' : 'Lihat semua konten'}
                </ButtonLink>
            </div>

            <div>
                {produce && (
                    <FormSection title="Produksi" about="Mulai setelah bahan rekamannya ada di tangan Anda.">
                        {produce.locked_reason ? (
                            <p>
                                {produce.locked_reason}{' '}
                                <Link href={`/products/${content.product_id}/edit`} className={textLink}>
                                    Buka halaman produk
                                </Link>
                            </p>
                        ) : (
                            <Act
                                url={`${url}/production`}
                                label="Mulai produksi"
                                acting="Memulai…"
                                onDone={focusStatus}
                            />
                        )}
                    </FormSection>
                )}
                {submit && !submit.locked_reason && (
                    <FormSection title="Review" about="Lanjut kalau video di bawah sudah versi yang ingin ditayangkan.">
                        <Act
                            url={`${url}/review`}
                            label="Lanjut ke Review"
                            acting="Melanjutkan…"
                            onDone={focusStatus}
                        />
                    </FormSection>
                )}
                {suggested_slot && video && (
                    <ReviewPanel
                        // Ticks made for a replaced video must not stay in the form...
                        key={video.id}
                        contentId={content.id}
                        videoId={video.id}
                        checks={checks}
                        suggestedSlot={suggested_slot}
                        onScheduled={focusStatus}
                    />
                )}
                {content.status === 'scheduled' && content.planned_at && (
                    <SchedulePanel
                        contentId={content.id}
                        productName={content.product_name}
                        plannedAt={content.planned_at}
                        caption={brief?.copy_text.caption}
                        onPublished={focusStatus}
                    />
                )}
                {content.tiktok_url && content.published_at && (
                    <FormSection title="Tayang" about="Tautan dan waktu ini tidak bisa diubah.">
                        <div className="flex flex-col items-start gap-2">
                            <p className="text-lead font-semibold">{formatDateTime(content.published_at)}</p>
                            <ExternalLink href={content.tiktok_url}>Buka di TikTok</ExternalLink>
                        </div>
                    </FormSection>
                )}
                {(video || submit) && (
                    <FinalVideo
                        contentId={content.id}
                        video={video}
                        canUpload={submit !== undefined}
                        onDone={focusStatus}
                    />
                )}
                {(brief || can_change_brief) && (
                    <BriefPanel
                        contentId={content.id}
                        brief={brief}
                        request={brief_request}
                        draftProblems={draft_problems}
                        materialWarning={material_warning}
                        canChange={can_change_brief}
                        telegram={telegram}
                        delivery={delivery}
                    />
                )}
                <Plan content={content} similar={similar_to} />
                <Score total={content.score} breakdown={breakdown} basis={basis} />
                {selectAction && (
                    <FormSection title="Pilih" about="Ide yang dipilih lanjut ke pembuatan brief.">
                        {selectAction.locked_reason ? (
                            <p>{selectAction.locked_reason}</p>
                        ) : (
                            <Select contentId={content.id} modes={mode_options} onDone={focusStatus} />
                        )}
                    </FormSection>
                )}
                {find('reject') && (
                    <FormSection title="Tolak" about="Ide yang ditolak bisa dikembalikan lagi.">
                        <ReasonForm
                            action={`${url}/rejection`}
                            hint="Contoh: sulit direkam sendirian."
                            submit="Tolak ide"
                            submitting="Menolak…"
                        />
                    </FormSection>
                )}
                {find('reopen') && (
                    <FormSection title="Kembalikan" about="Ide ini kembali ke daftar yang menunggu.">
                        <Reopen contentId={content.id} onDone={focusStatus} />
                    </FormSection>
                )}
                {find('revise') && (
                    <FormSection
                        title="Minta revisi"
                        about="Konten kembali ke Produksi supaya videonya bisa diganti. Checklist dikosongkan."
                    >
                        <ReasonForm
                            action={`${url}/revisions`}
                            field="note"
                            label="Catatan revisi"
                            hint="Contoh: hook belum terbaca di 3 detik pertama."
                            submit="Minta revisi"
                            submitting="Mengirim…"
                            onDone={focusStatus}
                        />
                    </FormSection>
                )}
                {find('cancel_schedule') && (
                    <FormSection
                        title="Batalkan jadwal"
                        about="Konten kembali ke Review. Batalkan juga jadwalnya di TikTok Studio."
                    >
                        <ReasonForm
                            action={`${url}/schedule-cancellations`}
                            hint="Contoh: stok produk habis."
                            submit="Batalkan jadwal"
                            submitting="Membatalkan…"
                            onDone={focusStatus}
                        />
                    </FormSection>
                )}
                {find('change_mode') && otherMode && (
                    <FormSection
                        title="Ganti mode"
                        about="Konten kembali ke Terpilih dan brief sekarang tidak dipakai lagi."
                    >
                        <ChangeMode contentId={content.id} mode={otherMode} onDone={focusStatus} />
                    </FormSection>
                )}
                {find('archive') && (
                    <FormSection title="Arsipkan" about="Untuk konten yang batal dibuat. Tidak bisa dikembalikan.">
                        <ReasonForm
                            action={`${url}/archive`}
                            hint="Contoh: produk ditarik penjual."
                            submit="Arsipkan konten"
                            submitting="Mengarsipkan…"
                            onDone={focusStatus}
                        />
                    </FormSection>
                )}
                {versions.length > 0 && <Versions versions={versions} />}
                {history.length > 0 && <StatusHistory changes={history} />}
            </div>
        </div>
    );
}

Show.layout = AppLayout;
