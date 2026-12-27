import { Link, usePage } from '@inertiajs/react';
import { type FocusEvent, type PointerEvent, useEffect, useRef, useState } from 'react';

import { gsap, pauseScroll, useGSAP, type Viewport, viewports } from '@/lib/motion';

interface Screen {
    name: string;
    description: string;
    href?: string;
}

const screens: Screen[] = [
    { name: 'Beranda', description: 'Langkah berikutnya dan target minggu ini', href: '/' },
    { name: 'Produk', description: 'Fakta, foto, dan komisi tiap produk', href: '/products' },
    { name: 'Riset', description: 'Catatan video yang sedang ramai', href: '/trend-references' },
    { name: 'Ide', description: 'Lima ide per produk, urut skor', href: '/ideas' },
    { name: 'Konten', description: 'Papan video menurut status', href: '/contents' },
    { name: 'Kalender', description: 'Jadwal dan video tayang per minggu', href: '/calendar' },
    { name: 'Performa', description: 'Angka tiap video dan perbandingannya' },
    { name: 'Pengaturan', description: 'Sambungan AI dan pemakaiannya hari ini', href: '/settings' },
];

const HOVER_OPEN_MS = 90;
const HOVER_CLOSE_MS = 280;

const line = 'absolute inset-x-0 h-0.5 bg-current transition-transform duration-200 ease-out';
const row =
    'grid min-h-11 grid-cols-[1fr_auto] items-baseline gap-x-4 gap-y-0.5 py-1.5 md:grid-cols-[5fr_7fr_7rem] md:gap-x-8 md:py-2 md:[@media(height<52rem)]:py-1';
const name = 'relative justify-self-start text-nav font-stretch-108%';
const linkName =
    'font-[620] transition-transform duration-200 ease-out before:absolute before:top-1/2 before:-left-11 before:h-0.75 before:w-7 before:origin-left before:scale-x-0 before:bg-mark before:transition-transform before:duration-200 before:ease-out group-hover:translate-x-11 group-hover:before:scale-x-100 group-focus-visible:translate-x-11 group-focus-visible:before:scale-x-100 group-aria-[current]:translate-x-11 group-aria-[current]:before:scale-x-100';
const about =
    'col-span-full text-pretty text-muted max-md:[@media(height<52rem)]:hidden md:col-span-1 md:col-start-2 md:row-start-1';

// A page below a screen, such as the form of one product, still belongs to that screen...
const isCurrent = (path: string, href: string) => path === href || (href !== '/' && path.startsWith(`${href}/`));

export function MenuToggle({ onOpen }: { onOpen: () => void }) {
    const path = usePage().url.split('?')[0];
    const [open, setOpen] = useState(false);
    const boxRef = useRef<HTMLDivElement>(null);
    const buttonRef = useRef<HTMLButtonElement>(null);
    const panelRef = useRef<HTMLDivElement>(null);
    const veilRef = useRef<HTMLDivElement>(null);
    const timelineRef = useRef<gsap.core.Timeline>(null);
    const openRef = useRef(false);
    const hoveredRef = useRef(false);
    const timerRef = useRef(0);

    const change = (next: boolean, byHover = false) => {
        window.clearTimeout(timerRef.current);
        if (next === openRef.current) {
            return;
        }
        openRef.current = next;
        hoveredRef.current = byHover;
        setOpen(next);
        pauseScroll(next);
        if (next) {
            onOpen();
        }
    };

    useGSAP(
        () => {
            gsap.matchMedia().add(viewports, ({ conditions }) => {
                const { phone, reduced } = conditions as Viewport;
                const from = phone ? 1 : -1;

                timelineRef.current = gsap
                    .timeline({ paused: true })
                    .set([panelRef.current, veilRef.current], { visibility: 'visible' }, 0)
                    .fromTo(
                        panelRef.current,
                        { yPercent: from * 100 },
                        { yPercent: 0, duration: 0.24, ease: 'power3.out' },
                        0.001,
                    )
                    .fromTo(veilRef.current, { opacity: 0 }, { opacity: 1, duration: 0.24 }, 0.001)
                    .fromTo(
                        '[data-row]',
                        { y: from * 24, opacity: 0 },
                        { y: 0, opacity: 1, duration: 0.18, stagger: { amount: 0.06 }, ease: 'power3.out' },
                        0.001,
                    )
                    .timeScale(reduced ? 1000 : 1);
                timelineRef.current.progress(openRef.current ? 1 : 0);
            });
        },
        { scope: boxRef },
    );

    useEffect(() => {
        const timeline = timelineRef.current;
        if (!timeline) {
            return;
        }
        const speed = window.matchMedia(viewports.reduced).matches ? 1000 : 1;
        if (open) {
            timeline.timeScale(speed).play();
        } else {
            timeline.timeScale(speed * 1.8).reverse();
        }
    }, [open]);

    useEffect(() => {
        if (!open) {
            return;
        }
        const close = (event: KeyboardEvent) => {
            if (event.key === 'Escape') {
                change(false);
                buttonRef.current?.focus();
            }
        };
        window.addEventListener('keydown', close);
        return () => window.removeEventListener('keydown', close);
    });

    useEffect(
        () => () => {
            window.clearTimeout(timerRef.current);
            pauseScroll(false);
        },
        [],
    );

    const toggle = () => {
        // A click right after a hover confirms the open panel instead of closing it...
        if (open && hoveredRef.current) {
            hoveredRef.current = false;
        } else {
            change(!open);
        }
    };

    const enter = (event: PointerEvent) => {
        if (event.pointerType !== 'mouse') {
            return;
        }
        window.clearTimeout(timerRef.current);
        if (!open) {
            timerRef.current = window.setTimeout(() => change(true, true), HOVER_OPEN_MS);
        }
    };

    const leave = (event: PointerEvent) => {
        if (event.pointerType !== 'mouse') {
            return;
        }
        window.clearTimeout(timerRef.current);
        if (open && hoveredRef.current) {
            timerRef.current = window.setTimeout(() => change(false), HOVER_CLOSE_MS);
        }
    };

    const blur = (event: FocusEvent) => {
        if (event.relatedTarget && !boxRef.current?.contains(event.relatedTarget)) {
            change(false);
        }
    };

    return (
        <>
            <div
                ref={veilRef}
                onClick={() => change(false)}
                className="invisible fixed inset-x-0 top-0 bottom-14 -z-20 bg-ground/80 md:bottom-0"
            />
            <nav
                ref={boxRef}
                aria-label="Utama"
                onPointerEnter={enter}
                onPointerLeave={leave}
                onBlur={blur}
                className="col-start-2"
            >
                <button
                    ref={buttonRef}
                    type="button"
                    aria-expanded={open}
                    aria-controls="menu"
                    onClick={toggle}
                    className="group flex min-h-11 items-center gap-3 px-3.5 font-semibold"
                >
                    <span aria-hidden="true" className="relative h-2 w-5.5">
                        <span
                            className={`${line} top-0 ${open ? 'translate-y-0.75 rotate-45' : 'group-hover:translate-x-0.75'}`}
                        />
                        <span
                            className={`${line} bottom-0 ${open ? '-translate-y-0.75 -rotate-45' : 'group-hover:-translate-x-0.75'}`}
                        />
                    </span>
                    Menu
                </button>

                <div
                    ref={panelRef}
                    id="menu"
                    data-lenis-prevent
                    className="invisible fixed inset-x-0 bottom-14 -z-10 max-h-[calc(100dvh-7rem)] overflow-y-auto overscroll-contain bg-sheet px-5 pt-8 pb-6 max-md:[@media(height<52rem)]:pt-5 md:top-0 md:bottom-auto md:max-h-dvh md:px-10 md:pt-28 md:pb-14 md:[@media(height<52rem)]:pt-24 md:[@media(height<52rem)]:pb-8"
                >
                    <ul>
                        {screens.map((screen) => (
                            <li key={screen.name} data-row>
                                {screen.href ? (
                                    <Link
                                        href={screen.href}
                                        aria-current={isCurrent(path, screen.href) ? 'page' : undefined}
                                        onClick={() => change(false)}
                                        className={`group ${row}`}
                                    >
                                        <span className={`${name} ${linkName}`}>{screen.name}</span>
                                        <span className={about}>{screen.description}</span>
                                    </Link>
                                ) : (
                                    <div className={row}>
                                        <span className={`${name} font-[480] text-muted`}>{screen.name}</span>
                                        <span className="text-sm text-muted md:col-start-3 md:text-right">
                                            Belum tersedia
                                        </span>
                                        <span className={about}>{screen.description}</span>
                                    </div>
                                )}
                            </li>
                        ))}
                    </ul>
                </div>
            </nav>
        </>
    );
}
