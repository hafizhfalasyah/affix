import { useGSAP } from '@gsap/react';
import gsap from 'gsap';
import { ScrollTrigger } from 'gsap/ScrollTrigger';
import { SplitText } from 'gsap/SplitText';
import Lenis from 'lenis';
import { useEffect } from 'react';

gsap.registerPlugin(useGSAP, ScrollTrigger, SplitText);

export { gsap, ScrollTrigger, useGSAP };

export const enterEase = 'expo.out';

// Shared by every `gsap.matchMedia` so the layouts and the motion change at the same widths...
export const viewports = {
    phone: '(width < 48rem)',
    tablet: '(48rem <= width < 64rem)',
    desktop: '(width >= 64rem)',
    low: '(height < 30rem)',
    reduced: '(prefers-reduced-motion: reduce)',
};

export type Viewport = Record<keyof typeof viewports, boolean>;

export function prefersReducedMotion() {
    return window.matchMedia(viewports.reduced).matches;
}

let lenis: Lenis | null = null;

export function useSmoothScroll() {
    useEffect(() => {
        if (prefersReducedMotion()) {
            return;
        }

        const instance = new Lenis({ lerp: 0.11 });
        const advance = (seconds: number) => instance.raf(seconds * 1000);

        lenis = instance;
        instance.on('scroll', () => ScrollTrigger.update());
        gsap.ticker.add(advance);
        gsap.ticker.lagSmoothing(0);

        return () => {
            gsap.ticker.remove(advance);
            gsap.ticker.lagSmoothing(500, 33);
            instance.destroy();
            lenis = null;
        };
    }, []);
}

export function pauseScroll(paused: boolean) {
    if (paused) {
        lenis?.stop();
    } else {
        lenis?.start();
    }
}

export function scrollToPosition(top: number) {
    if (lenis) {
        lenis.scrollTo(top, { duration: 1.1 });
    } else {
        window.scrollTo(0, top);
    }
}

export function revealLines(element: Element) {
    SplitText.create(element, {
        type: 'lines',
        mask: 'lines',
        autoSplit: true,
        onSplit: (split) =>
            gsap.from(split.lines, {
                yPercent: 110,
                duration: 1,
                stagger: 0.09,
                delay: 0.1,
                ease: enterEase,
                onComplete: () => split.revert(),
            }),
    });
}
