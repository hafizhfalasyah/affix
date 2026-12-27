import { Head } from '@inertiajs/react';
import { useRef, useState } from 'react';

import { FrameScene } from '@/components/frames/frame-scene';
import type { FrameStage, View } from '@/components/frames/scene';
import { ButtonLink } from '@/components/ui/button';
import { AppLayout } from '@/layouts/app-layout';
import {
    enterEase,
    gsap,
    prefersReducedMotion,
    revealLines,
    ScrollTrigger,
    scrollToPosition,
    useGSAP,
    type Viewport,
    viewports,
} from '@/lib/motion';

const stages = [
    { name: 'Ide', description: 'AFFIX mengusulkan lima ide dari satu produk. Anda yang memilih.' },
    { name: 'Terpilih', description: 'Ide pilihan Anda masuk antrean dengan mode manual.' },
    { name: 'Brief siap', description: 'Adegan, narasi, teks layar, dan cara merekam tanpa wajah sudah lengkap.' },
    {
        name: 'Produksi',
        description: 'Rekam dengan ponsel, edit di CapCut mengikuti brief, lalu unggah video finalnya.',
    },
    { name: 'Review', description: 'Putar videonya, periksa daftarnya, lalu jadwalkan atau minta revisi.' },
    { name: 'Terjadwal', description: 'Jadwalkan di TikTok Studio dan pasang tautan produknya.' },
    { name: 'Tayang', description: 'Tempel tautan video. Tayangan dan suka masuk dari TikTok.' },
    { name: 'Dievaluasi', description: 'Setelah tujuh hari, catat komisi dan satu pelajaran untuk ide berikutnya.' },
];

const lastStage = stages.length - 1;

// One status lasts 90% of the screen height. The first one starts after the opening has scrolled away...
const APPROACH = 100 / 90;

const drift = [
    { x: 0.2, y: 0.3 },
    { x: 0.5, y: 0.3 },
    { x: 1.1, y: 0.7 },
    { x: -0.7, y: 0.4 },
    { x: 0.9, y: 0.5 },
    { x: 0.3, y: 0.9 },
    { x: 0, y: 0.1 },
    { x: 0.5, y: 1.1 },
];

function framing({ phone, tablet, low }: Viewport) {
    if (low) {
        return {
            opening: { shiftX: 0.24, shiftY: 0, distance: 1.2, minAspect: 1.77, minHeight: 0 },
            story: { shiftX: 0.24, shiftY: 0, distance: 1.2, minAspect: 1.77, minHeight: 0 },
        };
    }
    if (phone) {
        return {
            opening: { shiftX: 0, shiftY: 0.235, distance: 1.95, minAspect: 0, minHeight: 640 },
            story: { shiftX: 0, shiftY: 0.19, distance: 1.75, minAspect: 0, minHeight: 640 },
        };
    }
    if (tablet) {
        return {
            opening: { shiftX: 0, shiftY: 0.165, distance: 1.66, minAspect: 0, minHeight: 900 },
            story: { shiftX: 0, shiftY: 0.13, distance: 1.35, minAspect: 0, minHeight: 900 },
        };
    }
    return {
        opening: { shiftX: 0.2, shiftY: 0, distance: 1, minAspect: 1.77, minHeight: 0 },
        story: { shiftX: 0.1, shiftY: -0.02, distance: 1, minAspect: 1.77, minHeight: 0 },
    };
}

/** Where an opening text fades on its way up: just before the clear bar, or before the frames when they sit above it. */
function fadeRange({ phone, tablet, low }: Viewport) {
    if (low) {
        return phone ? null : { start: '160px', end: '70px' };
    }
    if (phone) {
        return { start: '50%', end: '38%' };
    }
    return tablet ? { start: '61%', end: '48%' } : { start: '200px', end: '90px' };
}

function choreograph({ view, entrance, pieces, placements }: FrameStage) {
    gsap.matchMedia().add(viewports, ({ conditions }) => {
        const viewport = conditions as Viewport;
        const { opening, story } = framing(viewport);
        const views: View[] = [
            { x: 1.5, y: 0.35, z: 5.6, turn: -0.28, ...opening },
            ...drift.map((position) => ({ ...position, z: 5.7, turn: 0, ...story })),
        ];
        const jump = (index: number) => {
            Object.assign(view, views[index]);
            pieces.forEach((piece, i) => Object.assign(piece, placements[index][i]));
        };
        const scroll = { trigger: '#tahap', start: 'top bottom', end: 'bottom bottom' };

        jump(0);

        if (viewport.reduced) {
            ScrollTrigger.create({
                ...scroll,
                onUpdate: ({ progress }) => {
                    const position = progress * (APPROACH + stages.length) - APPROACH;
                    jump(position < 0 ? 0 : Math.min(lastStage, Math.floor(position)) + 1);
                },
            });
            return;
        }

        const timeline = gsap.timeline({ scrollTrigger: { ...scroll, scrub: 0.6 } });
        timeline.to(view, { ...views[1], duration: APPROACH, ease: 'power1.inOut' }, 0);
        pieces.forEach((piece, i) =>
            timeline.to(piece, { ...placements[1][i], duration: APPROACH, ease: 'power1.inOut' }, 0),
        );
        for (let index = 2; index < views.length; index++) {
            const arrival = APPROACH + index - 1;
            timeline.to(view, { ...views[index], duration: 0.6, ease: 'power2.inOut' }, arrival - 0.3);
            pieces.forEach((piece, i) =>
                timeline.to(
                    piece,
                    { ...placements[index][i], duration: 0.45, ease: 'power2.inOut' },
                    arrival - 0.52 + (i % 6) * 0.015,
                ),
            );
        }
        timeline.set({}, {}, APPROACH + stages.length);

        gsap.from(entrance, { z: 2.4, turn: -1.2, duration: 1.8, ease: enterEase });
    });
}

export default function Index() {
    const pageRef = useRef<HTMLDivElement>(null);
    const storyRef = useRef<ScrollTrigger>(null);
    const [current, setCurrent] = useState(0);

    useGSAP(
        () => {
            storyRef.current = ScrollTrigger.create({
                trigger: '#tahap',
                start: 'top top',
                end: 'bottom bottom',
                onUpdate: ({ progress }) => setCurrent(Math.min(lastStage, Math.floor(progress * stages.length))),
            });

            gsap.matchMedia().add(viewports, ({ conditions }) => {
                const fade = fadeRange(conditions as Viewport);
                if (!fade) {
                    return;
                }
                gsap.utils.toArray<Element>('[data-opening] :is(h1, p)').forEach((text) =>
                    gsap.to(text, {
                        opacity: 0,
                        ease: 'none',
                        scrollTrigger: {
                            trigger: text,
                            start: `clamp(top ${fade.start})`,
                            end: `top ${fade.end}`,
                            scrub: true,
                        },
                    }),
                );
            });

            if (!prefersReducedMotion()) {
                revealLines(gsap.utils.toArray<Element>('h1')[0]);
                gsap.from('[data-opening] div', {
                    y: 28,
                    opacity: 0,
                    duration: 0.8,
                    delay: 0.45,
                    ease: enterEase,
                });
            }
        },
        { scope: pageRef },
    );

    const show = (index: number) => {
        const story = storyRef.current;
        if (story) {
            scrollToPosition(story.start + ((index + 0.5) / stages.length) * (story.end - story.start));
        }
    };

    return (
        <div ref={pageRef}>
            <Head title="Beranda" />

            <div className="relative">
                <div className="absolute inset-0">
                    <FrameScene
                        choreograph={choreograph}
                        className="sticky top-0 block h-lvh w-full max-[36rem]:low:hidden"
                        stillClassName="block h-1/2 px-5 pt-14 pb-4 lg:absolute lg:top-1/4 lg:left-9/20 lg:w-9/25 lg:p-0 low:absolute low:top-1/4 low:left-11/20 low:w-2/5 low:p-0"
                    />
                </div>

                <section
                    data-opening
                    className="relative grid min-h-svh grid-rows-[auto_auto] content-start gap-5 px-5 pt-[50svh] pb-24 md:gap-7 md:px-10 md:pt-[61svh] lg:grid-rows-[1fr_auto] lg:content-stretch lg:pt-28 lg:pb-20 low:grid-rows-[auto_auto] low:content-start low:gap-4 low:pt-14 low:pb-20 md:low:pt-24"
                >
                    <h1 className="max-w-[7.6em] text-display font-[640] font-stretch-108% lg:self-center">
                        Mulai dari satu produk
                    </h1>
                    <div className="flex flex-col gap-3">
                        <p className="max-w-[30ch] text-lead">
                            Catat satu produk dan komisinya. Dari situ AFFIX menyusun ide, brief, sampai hasilnya.
                        </p>
                        <div className="mt-2">
                            <ButtonLink href="/products/create">Tambah produk</ButtonLink>
                        </div>
                    </div>
                </section>

                <section id="tahap" aria-labelledby="judul-tahap" className="relative h-[820svh]">
                    <div className="sticky top-0 h-svh overflow-clip">
                        <h2 id="judul-tahap" className="sr-only">
                            Delapan tahap setiap video
                        </h2>
                        <ol className="absolute inset-x-5 bottom-28 grid items-end max-md:[@media(height<40rem)]:bottom-20 md:inset-x-10 md:max-lg:[@media(height<50rem)]:bottom-14 lg:inset-y-0 lg:right-auto lg:w-[33vw] lg:max-w-140 lg:items-center low:inset-y-0 min-[36rem]:low:right-auto min-[36rem]:low:w-[44vw] low:items-center max-md:low:bottom-14 md:low:top-21">
                            {stages.map((stage, index) => (
                                <li
                                    key={stage.name}
                                    className={`col-start-1 row-start-1 flex flex-col gap-2 transition duration-500 ease-out md:gap-5 low:gap-3 ${
                                        index === current
                                            ? ''
                                            : `pointer-events-none opacity-0 ${index < current ? '-translate-y-9' : 'translate-y-9'}`
                                    }`}
                                >
                                    <h3 className="text-title font-[620] font-stretch-108%">{stage.name}</h3>
                                    <p className="max-w-[36ch] text-lead">{stage.description}</p>
                                </li>
                            ))}
                        </ol>
                        <ol className="absolute top-1/2 right-10 hidden -translate-y-1/2 lg:block lg:[@media(height<35rem)]:top-21 lg:[@media(height<35rem)]:translate-y-0 low:hidden">
                            {stages.map((stage, index) => (
                                <li key={stage.name}>
                                    <button
                                        type="button"
                                        aria-current={index === current ? 'step' : undefined}
                                        onClick={() => show(index)}
                                        className="flex min-h-11 w-full items-center justify-end gap-3 text-sm text-muted transition-colors after:h-0.5 after:w-10 after:origin-right after:scale-x-35 after:bg-current after:transition-transform after:duration-200 after:ease-out hover:text-ink aria-[current]:font-semibold aria-[current]:text-ink aria-[current]:after:scale-x-100"
                                    >
                                        {stage.name}
                                    </button>
                                </li>
                            ))}
                        </ol>
                    </div>
                </section>
            </div>

            <section
                data-solid-bar
                className="relative flex flex-col gap-10 bg-sheet px-5 pt-22 pb-32 md:gap-18 md:px-10 md:pt-34 md:pb-40"
            >
                <h2 className="max-w-[11em] text-headline font-[620] font-stretch-108%">
                    Satu video, satu catatan dari ide sampai komisi
                </h2>
                <p className="max-w-[44ch] text-lead">
                    Setiap keputusan, biaya, dan hasil tersimpan di catatan yang sama, jadi ide berikutnya dimulai dari
                    hasil Anda sendiri.
                </p>
            </section>
        </div>
    );
}

Index.layout = AppLayout;
