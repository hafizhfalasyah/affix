import IconAlertCircle from '@tabler/icons-react/icons/IconAlertCircle';
import { type ReactNode, useState } from 'react';

import { FormSection } from '@/components/ui/form-section';

export interface Scene {
    no: number;
    start_sec: number;
    end_sec: number;
    shot: string;
    action: string;
    on_screen_text: string;
    narration: string;
    tip: string;
    backup: string;
}

export interface BriefPayload {
    schema_version: number;
    summary: { goal: string; audience: string; key_message: string; duration_sec: number };
    hooks: { text: string; visual: string }[];
    chosen_hook: number;
    preparation: { items: string[]; phone_setup: string[]; location: string; face_safety: string[] };
    scenes: Scene[];
    editing_steps: string[];
    publishing: { caption: string; hashtags: string[]; suggested_slot: string; cart_product: string; steps: string[] };
    claims_used: { claim: string; source: string }[];
    warnings: string[];
}

export interface Brief {
    id: number;
    version: number;
    source_label: string;
    created_at: string;
    is_active: boolean;
    payload: BriefPayload;
    claim_labels: string[];
    copy_text: { narration: string; caption: string; full: string };
}

interface Props {
    brief: Brief;
    /** The control that switches to another hook, where that is allowed. */
    hookAction?: (hook: number) => ReactNode;
}

function Detail({ label, lead = false, children }: { label: string; lead?: boolean; children: ReactNode }) {
    return (
        <div className="min-w-0">
            <dt className="text-sm text-muted">{label}</dt>
            <dd className={lead ? 'text-lead font-semibold' : undefined}>{children}</dd>
        </div>
    );
}

function Bullets({ items }: { items: string[] }) {
    return (
        <ul className="list-disc space-y-1 pl-5">
            {items.map((item, index) => (
                <li key={`${index}-${item}`}>{item}</li>
            ))}
        </ul>
    );
}

function Steps({ items }: { items: string[] }) {
    return (
        <ol className="list-decimal space-y-3 pl-6">
            {items.map((item, index) => (
                <li key={`${index}-${item}`}>{item}</li>
            ))}
        </ol>
    );
}

function Scenes({ scenes }: { scenes: Scene[] }) {
    const [filmed, setFilmed] = useState<number[]>([]);
    const toggle = (no: number) =>
        setFilmed((current) => (current.includes(no) ? current.filter((other) => other !== no) : [...current, no]));

    return (
        <ol>
            {scenes.map((scene) => (
                <li
                    key={scene.no}
                    className="grid gap-x-8 gap-y-4 border-t border-hair py-6 first:border-t-0 first:pt-0 lg:grid-cols-[8rem_minmax(0,1fr)_minmax(0,1fr)] print:break-inside-avoid print:grid-cols-[7rem_minmax(0,1fr)_minmax(0,1fr)]"
                >
                    <label className="flex min-h-11 cursor-pointer items-start gap-3 self-start">
                        <input
                            type="checkbox"
                            checked={filmed.includes(scene.no)}
                            onChange={() => toggle(scene.no)}
                            className="mt-0.5 size-5 shrink-0 accent-ink"
                        />
                        <span>
                            <span className="font-semibold">Adegan {scene.no}</span>
                            <span className="block text-sm whitespace-nowrap text-muted">
                                Detik {scene.start_sec}–{scene.end_sec}
                            </span>
                            <span className="sr-only">sudah direkam</span>
                        </span>
                    </label>
                    <dl className="flex min-w-0 flex-col gap-4">
                        <Detail label="Rekam" lead>
                            {scene.action}
                        </Detail>
                        <Detail label="Kamera">{scene.shot}</Detail>
                    </dl>
                    <dl className="flex min-w-0 flex-col gap-4">
                        <Detail label="Ucapkan" lead>
                            {scene.narration}
                        </Detail>
                        <Detail label="Teks layar">{scene.on_screen_text}</Detail>
                    </dl>
                    <dl className="grid min-w-0 gap-x-8 gap-y-4 lg:col-span-2 lg:col-start-2 lg:grid-cols-2 print:col-span-2 print:col-start-2 print:grid-cols-2">
                        <Detail label="Tips">{scene.tip}</Detail>
                        <Detail label="Kalau sulit">{scene.backup}</Detail>
                    </dl>
                </li>
            ))}
        </ol>
    );
}

export function MaterialWarning({ children }: { children: string }) {
    return (
        <p className="flex max-w-[65ch] gap-2">
            <IconAlertCircle aria-hidden="true" className="size-6 shrink-0 text-mark" />
            {children}
        </p>
    );
}

/** The seven parts of a brief, written to be read at arm's length. */
export function BriefView({ brief, hookAction }: Props) {
    const { summary, hooks, chosen_hook, preparation, scenes, editing_steps, publishing, claims_used, warnings } =
        brief.payload;

    return (
        <div className="wrap-anywhere">
            <FormSection title="Ringkasan" about="Yang ingin dicapai video ini.">
                <dl className="flex flex-col gap-4">
                    <Detail label="Pesan utama" lead>
                        {summary.key_message}
                    </Detail>
                    <Detail label="Tujuan">{summary.goal}</Detail>
                    <Detail label="Penonton">{summary.audience}</Detail>
                    <Detail label="Durasi">{summary.duration_sec} detik</Detail>
                </dl>
            </FormSection>

            <FormSection title="Hook" about="Tiga pilihan pembuka. Yang dipakai direkam di adegan 1.">
                <ol className="flex flex-col gap-6">
                    {hooks.map((hook, index) => (
                        <li key={`${index}-${hook.text}`} className="flex flex-col items-start gap-1">
                            <p className="text-lead font-semibold">{hook.text}</p>
                            <p>{hook.visual}</p>
                            {index === chosen_hook ? (
                                <p className="flex min-h-11 items-center text-sm text-muted">Dipakai sekarang</p>
                            ) : (
                                hookAction?.(index)
                            )}
                        </li>
                    ))}
                </ol>
            </FormSection>

            <FormSection title="Persiapan" about="Siapkan semuanya sebelum mulai merekam.">
                <dl className="flex flex-col gap-4">
                    <Detail label="Barang">
                        <Bullets items={preparation.items} />
                    </Detail>
                    <Detail label="Pengaturan HP">
                        <Bullets items={preparation.phone_setup} />
                    </Detail>
                    <Detail label="Lokasi dan cahaya">{preparation.location}</Detail>
                    <Detail label="Jaga wajah tidak terlihat">
                        <Bullets items={preparation.face_safety} />
                    </Detail>
                </dl>
            </FormSection>

            <FormSection
                title="Adegan"
                about="Centang yang sudah direkam. Centang hilang saat halaman dimuat ulang atau brief berganti versi."
            >
                <Scenes scenes={scenes} />
            </FormSection>

            <FormSection title="Langkah edit" about="Kerjakan berurutan di CapCut.">
                <Steps items={editing_steps} />
            </FormSection>

            <FormSection title="Upload" about="Lewat TikTok Studio. AFFIX tidak mengunggah video.">
                <dl className="flex flex-col gap-4">
                    <Detail label="Caption">
                        {publishing.caption}
                        <span className="block">{publishing.hashtags.join(' ')}</span>
                    </Detail>
                    <Detail label="Jadwal">{publishing.suggested_slot}</Detail>
                    <Detail label="Produk di keranjang">{publishing.cart_product}</Detail>
                    <Detail label="Langkah">
                        <Steps items={publishing.steps} />
                    </Detail>
                </dl>
            </FormSection>

            <FormSection title="Klaim dan peringatan" about="Setiap klaim harus sama dengan data produk.">
                <dl className="flex flex-col gap-4">
                    {claims_used.length > 0 && (
                        <Detail label="Klaim">
                            <Bullets
                                items={claims_used.map(({ claim }, index) => `${claim} (${brief.claim_labels[index]})`)}
                            />
                        </Detail>
                    )}
                    {warnings.length > 0 && (
                        <Detail label="Perhatikan">
                            <Bullets items={warnings} />
                        </Detail>
                    )}
                </dl>
            </FormSection>
        </div>
    );
}
