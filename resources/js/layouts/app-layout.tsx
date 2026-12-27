import { Form, Link, usePage } from '@inertiajs/react';
import IconLogout from '@tabler/icons-react/icons/IconLogout';
import { type ReactNode, useEffect, useRef, useState } from 'react';

import { MenuToggle } from '@/components/menu-toggle';
import { Button } from '@/components/ui/button';
import { Wordmark } from '@/components/ui/wordmark';
import { gsap, prefersReducedMotion, ScrollTrigger, useGSAP, useSmoothScroll } from '@/lib/motion';

const NOTICE_MS = 6000;

function Notice() {
    const { flash } = usePage();
    const [expired, setExpired] = useState<typeof flash>();

    useEffect(() => {
        const timer = window.setTimeout(() => setExpired(flash), NOTICE_MS);
        return () => window.clearTimeout(timer);
    }, [flash]);

    return (
        <div
            role="status"
            className="pointer-events-none fixed inset-x-5 bottom-18 z-10 flex justify-center print:hidden md:inset-x-10 md:bottom-8 md:justify-end"
        >
            {flash.notice && flash !== expired && (
                <p className="rounded-control bg-ink px-5 py-3.5 font-semibold text-sheet">{flash.notice}</p>
            )}
        </div>
    );
}

export function AppLayout({ children }: { children: ReactNode }) {
    const { component, props } = usePage();
    const mainRef = useRef<HTMLElement>(null);
    const barRef = useRef<HTMLDivElement>(null);
    const accountRef = useRef<HTMLDivElement>(null);

    useSmoothScroll();

    useGSAP(
        () => {
            if (!prefersReducedMotion()) {
                gsap.from(mainRef.current, { opacity: 0, duration: 0.24, clearProps: 'opacity' });
            }

            // Pages mark the section whose arrival starts moving text under the bar...
            const covered = mainRef.current?.querySelector('[data-solid-bar]');
            if (covered) {
                ScrollTrigger.create({
                    trigger: covered,
                    start: 'top bottom',
                    onEnter: () => barRef.current?.setAttribute('data-solid', ''),
                    onLeaveBack: () => barRef.current?.removeAttribute('data-solid'),
                });
            }

            return () => barRef.current?.removeAttribute('data-solid');
        },
        { dependencies: [component], revertOnUpdate: true },
    );

    return (
        <>
            <a
                href="#isi"
                className="print:hidden fixed top-2 left-2 z-40 -translate-y-20 rounded-control bg-ink px-5 py-3 font-semibold text-sheet focus:translate-y-0"
            >
                Langsung ke isi
            </a>

            <header className="print:hidden">
                <Link
                    href="/"
                    aria-label="AFFIX, ke Beranda"
                    className="absolute top-2 left-5 z-30 flex min-h-11 items-center md:fixed md:top-5 md:left-10"
                >
                    <Wordmark />
                </Link>

                <div
                    ref={barRef}
                    className="fixed inset-x-0 bottom-0 z-20 grid h-14 grid-cols-[1fr_auto_1fr] items-center border-t border-hair bg-sheet px-2 md:top-0 md:bottom-auto md:h-21 md:border-0 md:bg-transparent md:px-6.5 md:transition-colors md:duration-200 md:data-solid:bg-sheet"
                >
                    <MenuToggle onOpen={() => accountRef.current?.hidePopover()} />

                    <button
                        type="button"
                        popoverTarget="akun"
                        className="col-start-3 min-h-11 justify-self-end px-3.5 font-semibold decoration-2 underline-offset-8 hover:underline"
                    >
                        Akun
                    </button>
                    <div
                        ref={accountRef}
                        id="akun"
                        popover="auto"
                        className="fixed inset-auto right-3 bottom-17 m-0 w-72 max-w-[calc(100vw-1.5rem)] rounded-control border border-hair bg-sheet px-5 py-4 text-ink md:top-19 md:right-10 md:bottom-auto"
                    >
                        <p className="font-semibold wrap-anywhere">{props.owner?.name}</p>
                        <Form action="/sign-out" method="post" className="mt-3">
                            {({ processing }) => (
                                <Button type="submit" variant="plain" disabled={processing}>
                                    <IconLogout aria-hidden="true" className="size-5" />
                                    {processing ? 'Keluar…' : 'Keluar'}
                                </Button>
                            )}
                        </Form>
                    </div>
                </div>
            </header>

            <main ref={mainRef} id="isi" tabIndex={-1} className="outline-none max-md:pb-14 print:pb-0">
                {children}
            </main>
            <Notice />
        </>
    );
}
