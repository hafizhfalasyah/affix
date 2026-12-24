import { useEffect, useRef, useState } from 'react';

import { gsap, prefersReducedMotion } from '@/lib/motion';

import framesDark from '../../../images/frames-dark.webp';
import framesLight from '../../../images/frames-light.webp';
import type { FrameStage } from './scene';

interface Props {
    /** Runs once the stage is ready. Its animations are reverted on unmount. */
    choreograph: (stage: FrameStage) => void;
    className: string;
    /** Places the still image, which replaces the canvas when WebGL is missing. */
    stillClassName: string;
}

export function FrameScene({ choreograph, className, stillClassName }: Props) {
    const canvasRef = useRef<HTMLCanvasElement>(null);
    const [failed, setFailed] = useState(false);
    const [attempt, setAttempt] = useState(0);

    useEffect(() => {
        const canvas = canvasRef.current;
        if (!canvas) {
            return;
        }

        const dark = window.matchMedia('(prefers-color-scheme: dark)');
        let stage: FrameStage | undefined;
        let context: gsap.Context | undefined;
        let requested = false;
        let visible = false;
        let unmounted = false;

        const load = async () => {
            try {
                const { createStage } = await import('./scene');
                if (unmounted) {
                    return;
                }
                const created = createStage(canvas, dark.matches);
                stage = created;
                context = gsap.context(() => choreograph(created));
            } catch {
                setFailed(true);
            }
        };

        const draw = () => {
            if (visible) {
                stage?.draw();
            }
        };
        // A graphics reset, common after sleep, empties the canvas for good. A new canvas starts over, or fails into the still...
        const restart = () => setAttempt((count) => count + 1);
        const recolor = () => stage?.setDark(dark.matches);
        const follow = ({ clientX, clientY }: PointerEvent) => {
            if (stage && visible) {
                gsap.to(stage.pointer, {
                    x: clientX / window.innerWidth - 0.5,
                    y: clientY / window.innerHeight - 0.5,
                    duration: 0.9,
                    ease: 'power3',
                    overwrite: true,
                });
            }
        };

        // A canvas hidden by CSS never intersects, so phones on sign-in never download the 3D code...
        const sight = new IntersectionObserver(([entry]) => {
            visible = entry.isIntersecting;
            if (visible && !requested) {
                requested = true;
                void load();
            }
        });
        const size = new ResizeObserver(() => {
            stage?.resize();
            draw();
        });

        sight.observe(canvas);
        size.observe(canvas);
        gsap.ticker.add(draw);
        canvas.addEventListener('webglcontextlost', restart);
        dark.addEventListener('change', recolor);
        if (window.matchMedia('(pointer: fine)').matches && !prefersReducedMotion()) {
            window.addEventListener('pointermove', follow);
        }

        return () => {
            unmounted = true;
            sight.disconnect();
            size.disconnect();
            gsap.ticker.remove(draw);
            canvas.removeEventListener('webglcontextlost', restart);
            dark.removeEventListener('change', recolor);
            window.removeEventListener('pointermove', follow);
            context?.revert();
            if (stage) {
                gsap.killTweensOf(stage.pointer);
                stage.dispose();
            }
        };
    }, [choreograph, attempt]);

    if (failed) {
        return (
            <div className={className}>
                <FrameStill className={stillClassName} />
            </div>
        );
    }

    return <canvas key={attempt} ref={canvasRef} aria-hidden="true" className={`pointer-events-none ${className}`} />;
}

export function FrameStill({ className }: { className: string }) {
    return (
        <picture aria-hidden="true" className={`pointer-events-none ${className}`}>
            <source srcSet={framesDark} media="(prefers-color-scheme: dark)" />
            <img src={framesLight} alt="" className="size-full object-contain" />
        </picture>
    );
}
