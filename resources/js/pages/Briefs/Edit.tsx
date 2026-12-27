import { Head, useForm } from '@inertiajs/react';
import IconPlus from '@tabler/icons-react/icons/IconPlus';
import IconTrash from '@tabler/icons-react/icons/IconTrash';
import { type FormEvent, useEffect, useRef, useState } from 'react';

import type { BriefPayload } from '@/components/briefs/brief-view';
import { Button, ButtonLink } from '@/components/ui/button';
import { FieldError } from '@/components/ui/field-error';
import { FormSection } from '@/components/ui/form-section';
import { PageHeader } from '@/components/ui/page-header';
import { SelectField } from '@/components/ui/select-field';
import { TextArea } from '@/components/ui/text-area';
import { TextField } from '@/components/ui/text-field';
import { AppLayout } from '@/layouts/app-layout';

interface Source {
    value: string;
    label: string;
    is_filled: boolean;
}

interface Props {
    payload: BriefPayload;
    problems: { field: string; message: string }[];
    sources: Source[];
    version: number | null;
    target_duration_sec: number;
    content_id: number;
    title: string;
}

const MIN_SCENES = 3;
const MAX_SCENES = 8;
const MAX_CLAIMS = 20;
const MAX_SECOND = 999;
const sceneTexts = [
    { key: 'shot', label: 'Posisi kamera' },
    { key: 'action', label: 'Gerakan' },
    { key: 'narration', label: 'Narasi' },
    { key: 'on_screen_text', label: 'Teks layar' },
    { key: 'tip', label: 'Tips' },
    { key: 'backup', label: 'Cadangan kalau sulit' },
] as const;

type SceneDraft = { key: number; end_sec: string } & Record<(typeof sceneTexts)[number]['key'], string>;

let lastKey = 0;
const nextKey = () => ++lastKey;

const toLines = (text: string) =>
    text
        .split('\n')
        .map((line) => line.trim())
        .filter(Boolean);

/** Blank or unreadable text becomes 0, which the server refuses beside the right scene. */
const toSecond = (text: string) => (/^\d+$/.test(text.trim()) ? Math.min(Number(text), MAX_SECOND) : 0);

/** The payload as text fields: one item per line, and only the times that can be typed. */
function toDraft(payload: BriefPayload) {
    const { summary, preparation, publishing } = payload;

    return {
        goal: summary.goal,
        audience: summary.audience,
        key_message: summary.key_message,
        hooks: [0, 1, 2].map((index) => payload.hooks[index] ?? { text: '', visual: '' }),
        items: preparation.items.join('\n'),
        phone_setup: preparation.phone_setup.join('\n'),
        location: preparation.location,
        face_safety: preparation.face_safety.join('\n'),
        scenes: payload.scenes.map(({ end_sec, shot, action, narration, on_screen_text, tip, backup }): SceneDraft => ({
            key: nextKey(),
            end_sec: String(end_sec),
            shot,
            action,
            narration,
            on_screen_text,
            tip,
            backup,
        })),
        editing_steps: payload.editing_steps.join('\n'),
        caption: publishing.caption,
        hashtags: publishing.hashtags.join(' '),
        suggested_slot: publishing.suggested_slot,
        cart_product: publishing.cart_product,
        steps: publishing.steps.join('\n'),
        claims: payload.claims_used.map((claim) => ({ key: nextKey(), ...claim })),
        warnings: payload.warnings.join('\n'),
    };
}

type Draft = ReturnType<typeof toDraft>;

const startOf = (scenes: SceneDraft[], index: number) => (index === 0 ? 0 : toSecond(scenes[index - 1].end_sec));

function toPayload(draft: Draft, chosenHook: number, duration: number): BriefPayload {
    return {
        schema_version: 1,
        summary: {
            goal: draft.goal,
            audience: draft.audience,
            key_message: draft.key_message,
            duration_sec: duration,
        },
        hooks: draft.hooks,
        chosen_hook: chosenHook,
        preparation: {
            items: toLines(draft.items),
            phone_setup: toLines(draft.phone_setup),
            location: draft.location,
            face_safety: toLines(draft.face_safety),
        },
        scenes: draft.scenes.map(({ key: _key, end_sec, ...texts }, index) => ({
            ...texts,
            no: index + 1,
            start_sec: startOf(draft.scenes, index),
            end_sec: toSecond(end_sec),
        })),
        editing_steps: toLines(draft.editing_steps),
        publishing: {
            caption: draft.caption,
            hashtags: draft.hashtags.split(/\s+/).filter(Boolean),
            suggested_slot: draft.suggested_slot,
            cart_product: draft.cart_product,
            steps: toLines(draft.steps),
        },
        claims_used: draft.claims.map(({ claim, source }) => ({ claim, source })),
        warnings: toLines(draft.warnings),
    };
}

const focusLater = (id: string) => window.requestAnimationFrame(() => document.getElementById(id)?.focus());

export default function Edit({ payload, problems, sources, version, target_duration_sec, content_id, title }: Props) {
    const formRef = useRef<HTMLFormElement>(null);
    // A refusal reloads the props with the newest version, which this form was not based on...
    const [basedOn] = useState(version);
    // A draft may name a hook that does not exist...
    const chosenHook = payload.chosen_hook < 3 ? payload.chosen_hook : 0;
    const { data, setData, transform, post, processing, ...form } = useForm(() => toDraft(payload));
    const refused = Object.keys(form.errors).length > 0;
    const errors: Record<string, string | undefined> = refused
        ? form.errors
        : Object.fromEntries(problems.map(({ field, message }) => [field, message]));

    useEffect(() => {
        if (Object.keys(form.errors).length > 0) {
            formRef.current?.querySelector<HTMLElement>('[aria-invalid="true"]')?.focus();
        }
    }, [form.errors]);

    /** A list is one text area, so an error in any of its items belongs to it. */
    const errorAt = (path: string) =>
        errors[path] ?? errors[Object.keys(errors).find((key) => key.startsWith(`${path}.`)) ?? ''];

    type TextKey = { [Key in keyof Draft]: Draft[Key] extends string ? Key : never }[keyof Draft];
    const text = (key: TextKey, path: string) => ({
        id: path,
        value: data[key],
        error: errorAt(path),
        onChange: (event: { target: { value: string } }) => setData(key, event.target.value),
    });

    const setHook = (index: number, change: Partial<Draft['hooks'][number]>) =>
        setData(
            'hooks',
            data.hooks.map((hook, other) => (other === index ? { ...hook, ...change } : hook)),
        );
    const setScene = (index: number, change: Partial<SceneDraft>) =>
        setData(
            'scenes',
            data.scenes.map((scene, other) => (other === index ? { ...scene, ...change } : scene)),
        );
    const setClaim = (index: number, change: { claim?: string; source?: string }) =>
        setData(
            'claims',
            data.claims.map((claim, other) => (other === index ? { ...claim, ...change } : claim)),
        );

    const addScene = () => {
        const empty = { shot: '', action: '', narration: '', on_screen_text: '', tip: '', backup: '' };
        setData('scenes', [...data.scenes, { key: nextKey(), end_sec: String(target_duration_sec), ...empty }]);
        focusLater(`scenes.${data.scenes.length}.end_sec`);
    };
    const removeScene = (index: number) => {
        setData(
            'scenes',
            data.scenes.filter((_, other) => other !== index),
        );
        focusLater('jumlah-adegan');
    };
    const addClaim = () => {
        const source = sources.find(({ is_filled }) => is_filled)?.value ?? '';
        setData('claims', [...data.claims, { key: nextKey(), claim: '', source }]);
        focusLater(`claims_used.${data.claims.length}.claim`);
    };
    const removeClaim = (index: number) => {
        setData(
            'claims',
            data.claims.filter((_, other) => other !== index),
        );
        focusLater('tambah-klaim');
    };

    const save = (event: FormEvent) => {
        event.preventDefault();
        transform((draft) => ({
            version: basedOn,
            payload: JSON.stringify(toPayload(draft, chosenHook, target_duration_sec)),
        }));
        post(`/contents/${content_id}/briefs`, { preserveScroll: 'errors' });
    };

    return (
        <div data-solid-bar className="flex flex-col gap-10 px-5 pt-20 md:px-10 md:pt-32">
            <Head title={`Sunting brief: ${title}`} />

            <div className="flex flex-col items-start gap-3 wrap-anywhere">
                <PageHeader title="Sunting brief">{title}</PageHeader>
                <p className="max-w-[65ch]">Disimpan sebagai versi baru. Versi yang lama tetap ada.</p>
                {problems.length > 0 && !refused && (
                    <div className="flex flex-col gap-2">
                        <p className="font-semibold">Yang perlu diperbaiki</p>
                        <ul className="list-disc space-y-1 pl-5">
                            {problems.map(({ field, message }) => (
                                <li key={`${field}-${message}`}>{message}</li>
                            ))}
                        </ul>
                    </div>
                )}
                <ButtonLink variant="plain" href={`/contents/${content_id}`}>
                    Batal dan kembali ke konten
                </ButtonLink>
            </div>

            <form ref={formRef} onSubmit={save} noValidate>
                <FormSection title="Ringkasan" about={`Durasi video ${target_duration_sec} detik.`}>
                    <TextArea label="Tujuan" rows={2} required {...text('goal', 'summary.goal')} />
                    <TextArea label="Penonton" rows={2} required {...text('audience', 'summary.audience')} />
                    <TextArea label="Pesan utama" rows={2} required {...text('key_message', 'summary.key_message')} />
                </FormSection>

                <FormSection
                    title="Hook"
                    about="Mengubah hook di sini tidak mengubah adegan 1. Untuk mengganti hook yang dipakai, buka halaman kontennya."
                >
                    {data.hooks.map((hook, index) => (
                        <fieldset key={index} className="flex flex-col gap-4">
                            <legend className="mb-2 font-semibold">
                                Pilihan {index + 1}
                                {index === chosenHook && ', dipakai sekarang'}
                            </legend>
                            <TextField
                                id={`hooks.${index}.text`}
                                label="Teks"
                                required
                                value={hook.text}
                                error={errors[`hooks.${index}.text`]}
                                onChange={(event) => setHook(index, { text: event.target.value })}
                            />
                            <TextArea
                                id={`hooks.${index}.visual`}
                                label="Gambar"
                                rows={2}
                                required
                                value={hook.visual}
                                error={errors[`hooks.${index}.visual`]}
                                onChange={(event) => setHook(index, { visual: event.target.value })}
                            />
                        </fieldset>
                    ))}
                </FormSection>

                <FormSection title="Persiapan" about="Tulis satu hal per baris.">
                    <TextArea label="Barang" required {...text('items', 'preparation.items')} />
                    <TextArea label="Pengaturan HP" required {...text('phone_setup', 'preparation.phone_setup')} />
                    <TextArea
                        label="Lokasi dan cahaya"
                        rows={2}
                        required
                        {...text('location', 'preparation.location')}
                    />
                    <TextArea
                        label="Jaga wajah tidak terlihat"
                        hint="Paling sedikit 2 baris."
                        required
                        {...text('face_safety', 'preparation.face_safety')}
                    />
                </FormSection>

                <FormSection
                    title="Adegan"
                    about={`${MIN_SCENES} sampai ${MAX_SCENES} adegan. Adegan 1 selesai paling lambat di detik 3, yang terakhir tepat di detik ${target_duration_sec}.`}
                >
                    <p id="jumlah-adegan" tabIndex={-1} className="font-semibold outline-none">
                        {data.scenes.length} adegan
                    </p>
                    {data.scenes.map((scene, index) => {
                        const path = `scenes.${index}`;
                        const start = startOf(data.scenes, index);
                        const seconds = Math.max(0, toSecond(scene.end_sec) - start);
                        const hints: Partial<Record<keyof SceneDraft, string>> = {
                            narration: `Maksimal ${Math.ceil(seconds * 2.5)} kata untuk ${seconds} detik.`,
                            on_screen_text: 'Maksimal 8 kata.',
                        };

                        return (
                            <fieldset key={scene.key} className="flex flex-col gap-4 border-t border-hair pt-6">
                                <legend className="float-left mb-2 w-full text-lead font-semibold">
                                    Adegan {index + 1}
                                </legend>
                                <TextField
                                    id={`${path}.end_sec`}
                                    label="Selesai di detik"
                                    hint={`Mulai di detik ${start}.`}
                                    inputMode="numeric"
                                    required
                                    value={scene.end_sec}
                                    error={errors[`${path}.end_sec`]}
                                    onChange={(event) => setScene(index, { end_sec: event.target.value })}
                                />
                                {sceneTexts.map(({ key, label }) => (
                                    <TextArea
                                        key={key}
                                        id={`${path}.${key}`}
                                        label={label}
                                        hint={hints[key]}
                                        rows={2}
                                        required
                                        value={scene[key]}
                                        error={errors[`${path}.${key}`]}
                                        onChange={(event) => setScene(index, { [key]: event.target.value })}
                                    />
                                ))}
                                {data.scenes.length > MIN_SCENES && (
                                    <div>
                                        <Button variant="plain" type="button" onClick={() => removeScene(index)}>
                                            <IconTrash aria-hidden="true" className="size-5" />
                                            Hapus adegan {index + 1}
                                        </Button>
                                    </div>
                                )}
                            </fieldset>
                        );
                    })}
                    <FieldError>{errors.scenes}</FieldError>
                    {data.scenes.length < MAX_SCENES && (
                        <div>
                            <Button variant="plain" type="button" onClick={addScene}>
                                <IconPlus aria-hidden="true" className="size-5" />
                                Tambah adegan
                            </Button>
                        </div>
                    )}
                </FormSection>

                <FormSection title="Langkah edit" about="Berurutan, satu langkah per baris.">
                    <TextArea
                        label="Langkah di CapCut"
                        hint="Paling sedikit 6 baris."
                        rows={8}
                        required
                        {...text('editing_steps', 'editing_steps')}
                    />
                </FormSection>

                <FormSection title="Upload" about="Yang ditempel dan diatur di TikTok Studio.">
                    <TextArea
                        label="Caption"
                        hint={`${Array.from(data.caption).length} dari 150 karakter.`}
                        rows={3}
                        required
                        {...text('caption', 'publishing.caption')}
                    />
                    <TextField
                        label="Tagar"
                        hint="3 sampai 5, dipisah spasi. Contoh: #kaospria #outfitpria"
                        required
                        {...text('hashtags', 'publishing.hashtags')}
                    />
                    <TextField label="Jadwal" required {...text('suggested_slot', 'publishing.suggested_slot')} />
                    <TextField
                        label="Produk di keranjang"
                        required
                        {...text('cart_product', 'publishing.cart_product')}
                    />
                    <TextArea
                        label="Langkah upload"
                        hint="Paling sedikit 5 baris."
                        rows={6}
                        required
                        {...text('steps', 'publishing.steps')}
                    />
                </FormSection>

                <FormSection
                    title="Klaim dan peringatan"
                    about="Klaim hanya boleh memakai data produk yang sudah diisi. Isi paling sedikit satu klaim atau peringatan."
                >
                    {data.claims.map((claim, index) => {
                        const path = `claims_used.${index}`;

                        return (
                            <fieldset key={claim.key} className="flex flex-col gap-4">
                                <legend className="mb-2 font-semibold">Klaim {index + 1}</legend>
                                <TextField
                                    id={`${path}.claim`}
                                    label="Isi klaim"
                                    required
                                    value={claim.claim}
                                    error={errors[`${path}.claim`]}
                                    onChange={(event) => setClaim(index, { claim: event.target.value })}
                                />
                                <SelectField
                                    id={`${path}.source`}
                                    label="Sumber di data produk"
                                    value={claim.source}
                                    error={errors[`${path}.source`]}
                                    onChange={(event) => setClaim(index, { source: event.target.value })}
                                >
                                    {sources.map(({ value, label, is_filled }) => (
                                        <option key={value} value={value}>
                                            {is_filled ? label : `${label} (belum diisi)`}
                                        </option>
                                    ))}
                                </SelectField>
                                <div>
                                    <Button variant="plain" type="button" onClick={() => removeClaim(index)}>
                                        <IconTrash aria-hidden="true" className="size-5" />
                                        Hapus klaim {index + 1}
                                    </Button>
                                </div>
                            </fieldset>
                        );
                    })}
                    <FieldError>{errors.claims_used}</FieldError>
                    {data.claims.length < MAX_CLAIMS && (
                        <div>
                            <Button id="tambah-klaim" variant="plain" type="button" onClick={addClaim}>
                                <IconPlus aria-hidden="true" className="size-5" />
                                Tambah klaim
                            </Button>
                        </div>
                    )}
                    <TextArea label="Peringatan" hint="Satu per baris." {...text('warnings', 'warnings')} />
                </FormSection>

                <div className="flex flex-col items-start gap-3 border-t border-hair py-10 lg:pl-[19.5rem]">
                    <FieldError>{errors.payload}</FieldError>
                    <Button type="submit" disabled={processing}>
                        {processing ? 'Menyimpan…' : 'Simpan versi baru'}
                    </Button>
                </div>
            </form>
        </div>
    );
}

Edit.layout = AppLayout;
