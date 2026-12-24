import { Form, Head } from '@inertiajs/react';

import { FrameScene, FrameStill } from '@/components/frames/frame-scene';
import type { FrameStage } from '@/components/frames/scene';
import { Button } from '@/components/ui/button';
import { PageHeader } from '@/components/ui/page-header';
import { TextField } from '@/components/ui/text-field';
import { Wordmark } from '@/components/ui/wordmark';
import { enterEase, gsap, prefersReducedMotion, type Viewport, viewports } from '@/lib/motion';

function choreograph({ view, entrance }: FrameStage) {
    gsap.matchMedia().add(viewports, ({ conditions }) => {
        const { tablet } = conditions as Viewport;
        const framing = tablet
            ? { shiftX: 0.27, distance: 1.9, minAspect: 0 }
            : { shiftX: 0.2, distance: 1, minAspect: 1.77 };
        Object.assign(view, { x: 1.5, y: 0.35, z: 5.6, turn: -0.28, ...framing });
    });

    if (!prefersReducedMotion()) {
        gsap.from(entrance, { z: 2.4, turn: -1.2, duration: 1.8, ease: enterEase });
    }
}

export default function Create() {
    return (
        <main className="relative min-h-svh overflow-x-clip px-5 py-2 md:px-10 md:py-5">
            <Head title="Masuk" />

            <FrameScene
                choreograph={choreograph}
                className="absolute inset-0 hidden size-full md:block"
                stillClassName="absolute inset-y-0 right-0 block w-1/2 pr-10"
            />

            <div className="relative flex min-h-11 items-center">
                <Wordmark />
            </div>
            <FrameStill className="mx-auto mt-2 block h-[25svh] md:hidden low:absolute low:top-0 low:right-5 low:mt-0 low:h-svh low:w-2/5 max-[36rem]:low:hidden" />

            <div className="relative flex flex-col gap-8 pt-6 pb-10 md:min-h-[calc(100svh-6rem)] md:w-[38vw] md:max-w-105 md:justify-center md:pt-0 low:gap-5 low:pt-2 min-[36rem]:low:w-[44vw]">
                <PageHeader title="Masuk">Lanjutkan dari langkah terakhir Anda.</PageHeader>

                <Form action="/sign-in" method="post" resetOnError={['password']} className="flex flex-col gap-5">
                    {({ errors, processing }) => (
                        <>
                            <TextField
                                id="email"
                                label="Email"
                                type="email"
                                autoComplete="username"
                                required
                                error={errors.email}
                            />
                            <TextField
                                id="password"
                                label="Kata sandi"
                                type="password"
                                autoComplete="current-password"
                                required
                                error={errors.password}
                            />
                            <Button type="submit" disabled={processing}>
                                {processing ? 'Memeriksa…' : 'Masuk'}
                            </Button>
                        </>
                    )}
                </Form>
            </div>
        </main>
    );
}
