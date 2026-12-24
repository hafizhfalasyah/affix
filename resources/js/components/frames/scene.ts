import {
    DirectionalLight,
    ExtrudeGeometry,
    Group,
    Mesh,
    MeshPhysicalMaterial,
    NeutralToneMapping,
    PCFShadowMap,
    PerspectiveCamera,
    PMREMGenerator,
    Scene,
    Shape,
    WebGLRenderer,
} from 'three';
import { RoomEnvironment } from 'three/examples/jsm/environments/RoomEnvironment.js';

interface Placement {
    x: number;
    y: number;
    z: number;
    pitch: number;
    yaw: number;
    roll: number;
    scale: number;
}

export interface View {
    x: number;
    y: number;
    z: number;
    turn: number;
    shiftX: number;
    shiftY: number;
    distance: number;
    /** On a canvas narrower or shorter than this, the camera backs away so the frames stay clear of the text. */
    minAspect: number;
    minHeight: number;
}

type Tuple = [x: number, y: number, z: number, pitch: number, yaw: number, roll: number, scale: number];

interface Pose {
    chosen: Tuple;
    strips?: Tuple[];
    others: Tuple[];
}

const WIDTH = 0.9;
const HEIGHT = 1.6;
const DEPTH = 0.05;
const CORNER = 0.075;
const STRIP_HEIGHTS = [0.3, 0.38, 0.34, 0.32, 0.26];

// Light changes these on screen, so they are matched to the tokens by eye. DESIGN.md says what to change with them...
const ACCENT = '#cf2f0a';
const PLAIN = { light: '#14171a', dark: '#39414a' };
const KEY_LIGHT = '#ffffff';
const RIM_LIGHT = '#dfe8ff';

const hidden: Tuple = [0, 0, -2.5, 0, 0, 0, 0.001];
const joined = STRIP_HEIGHTS.map((): Tuple => [0, 0, 0, 0, 0, 0, 1]);
const none = Array.from({ length: 6 }, () => hidden);
const beside = (place: (slot: number) => Tuple) => [...[-2, -1, 1, 2].map(place), hidden, hidden];

// The opening, then one pose for each of the eight statuses. The chosen frame is always the accent...
const poses: Pose[] = [
    {
        chosen: [-0.3, -0.12, 0.7, 0, -0.3, 0, 1.02],
        others: [
            ...[1, 2, 3, 4].map((k): Tuple => [-0.3 + k * 0.2, -0.12 + k * 0.07, 0.7 - k * 0.52, 0, -0.3, 0, 1.02]),
            hidden,
            hidden,
        ],
    },
    {
        chosen: [0, 0.03, 0.12, 0, 0, 0, 0.72],
        others: beside((slot) => [
            slot * 0.31,
            0.03 - Math.abs(slot) * 0.05,
            -Math.abs(slot) * 0.18,
            0,
            -slot * 0.16,
            -slot * 0.075,
            0.72,
        ]),
    },
    {
        chosen: [0, 0, 0.75, 0, -0.28, 0, 1],
        others: beside((slot) => [slot * 0.34, 0.05, -1.5 - Math.abs(slot) * 0.2, 0, -slot * 0.2, -slot * 0.05, 0.78]),
    },
    {
        chosen: [0, 0, 0.2, 0.08, -0.55, 0, 0.92],
        strips: STRIP_HEIGHTS.map((_, i): Tuple => [i % 2 ? 0.09 : -0.09, (2 - i) * 0.13, (2 - i) * 0.06, 0, 0, 0, 1]),
        others: none,
    },
    {
        chosen: [-0.12, 0, 0.3, 0, 0.32, 0, 1],
        strips: [
            ...joined.slice(0, 3),
            ...[0, 1].map((k): Tuple => [0.16 + k * 0.2, -0.04 - k * 0.04, 0.1 + k * 0.12, 0, 0.25 + k * 0.2, 0, 1]),
        ],
        others: none,
    },
    {
        chosen: [0.1, 0, 0.45, 0, -0.95, 0, 1.08],
        others: [[-0.42, 0, -0.5, 0, -0.95, 0, 1.08], ...none.slice(1)],
    },
    {
        chosen: [0.06, 0.18, 0, 0, 0.98, 0, 0.62],
        others: [-3, -2, -1, 1, 2, 3].map((day): Tuple => [0.06 + day * 0.235, 0, 0, 0, 0.98, 0, 0.62]),
    },
    { chosen: [0, 0, 0.7, 0, 0.2, 0, 1.08], others: none },
    {
        chosen: [0.05, -0.27, 0.25, -1.18, 0, 0.1, 0.86],
        others: [
            [0.02, -0.39, 0.25, -1.18, 0, 0.03, 0.86],
            [0.08, -0.51, 0.25, -1.18, 0, 0.15, 0.86],
            [0.02, -0.63, 0.25, -1.18, 0, 0.03, 0.86],
            [0.05, 0.42, -0.75, 0, -0.2, 0, 0.78],
            hidden,
            hidden,
        ],
    },
];

const placements = poses.map(({ chosen, strips = joined, others }) =>
    [chosen, ...strips, ...others].map(([x, y, z, pitch, yaw, roll, scale]): Placement => ({
        x,
        y,
        z,
        pitch,
        yaw,
        roll,
        scale,
    })),
);

function panel(bottom: number, top: number, roundBottom: boolean, roundTop: boolean) {
    const x = WIDTH / 2;
    const low = roundBottom ? CORNER : 0.001;
    const high = roundTop ? CORNER : 0.001;
    const shape = new Shape();

    shape.moveTo(-x + low, bottom);
    shape.lineTo(x - low, bottom);
    shape.quadraticCurveTo(x, bottom, x, bottom + low);
    shape.lineTo(x, top - high);
    shape.quadraticCurveTo(x, top, x - high, top);
    shape.lineTo(-x + high, top);
    shape.quadraticCurveTo(-x, top, -x, top - high);
    shape.lineTo(-x, bottom + low);
    shape.quadraticCurveTo(-x, bottom, -x + low, bottom);

    return new ExtrudeGeometry(shape, {
        depth: DEPTH,
        bevelSize: 0.007,
        bevelOffset: -0.007,
        bevelThickness: 0.007,
        bevelSegments: 3,
        curveSegments: 20,
    }).translate(0, 0, -DEPTH / 2);
}

function glossy(color: string, shine: number) {
    return new MeshPhysicalMaterial({
        color,
        roughness: 0.42,
        specularIntensity: shine,
        clearcoat: 0.7 * shine,
        clearcoatRoughness: 0.18,
    });
}

export type FrameStage = ReturnType<typeof createStage>;

export function createStage(canvas: HTMLCanvasElement, dark: boolean) {
    const renderer = new WebGLRenderer({
        canvas,
        antialias: true,
        alpha: true,
        // Software rendering would stutter, so it gets the still image instead...
        failIfMajorPerformanceCaveat: true,
    });
    renderer.toneMapping = NeutralToneMapping;
    renderer.shadowMap.enabled = true;
    renderer.shadowMap.type = PCFShadowMap;

    const scene = new Scene();
    const generator = new PMREMGenerator(renderer);
    const room = new RoomEnvironment();
    const environment = generator.fromScene(room, 0.04);
    scene.environment = environment.texture;
    room.dispose();
    generator.dispose();

    const key = new DirectionalLight(KEY_LIGHT, 2);
    key.position.set(-3, 4, 4);
    key.castShadow = true;
    key.shadow.mapSize.set(2048, 2048);
    Object.assign(key.shadow.camera, { left: -1.8, right: 1.8, top: 1.8, bottom: -1.8, near: 1, far: 12 });
    key.shadow.bias = -0.0008;
    key.shadow.normalBias = 0.02;
    key.shadow.radius = 5;
    const rim = new DirectionalLight(RIM_LIGHT, 2);
    rim.position.set(4, 2, -3);

    const camera = new PerspectiveCamera(26, 1, 0.05, 60);
    const plain = glossy(PLAIN.light, 1);
    const accent = glossy(ACCENT, 0.22);
    const whole = panel(-HEIGHT / 2, HEIGHT / 2, true, true);
    const solid = (geometry: ExtrudeGeometry, material: MeshPhysicalMaterial) => {
        const mesh = new Mesh(geometry, material);
        mesh.castShadow = true;
        mesh.receiveShadow = true;
        return mesh;
    };

    let top = HEIGHT / 2;
    const strips = STRIP_HEIGHTS.map((height, i) => {
        const strip = solid(panel(top - height, top, i === STRIP_HEIGHTS.length - 1, i === 0), accent);
        top -= height;
        return strip;
    });
    const chosen = new Group().add(...strips);
    const others = none.map(() => solid(whole, plain));
    const frames = new Group().add(chosen, ...others);
    const parts = [chosen, ...strips, ...others];
    scene.add(key, rim, frames);

    const view: View = { x: 0, y: 0, z: 5.7, turn: 0, shiftX: 0, shiftY: 0, distance: 1, minAspect: 0, minHeight: 0 };
    const entrance = { z: 0, turn: 0 };
    const pointer = { x: 0, y: 0 };
    const pieces = placements[0].map((placement) => ({ ...placement }));

    const setDark = (value: boolean) => {
        plain.color.set(value ? PLAIN.dark : PLAIN.light);
        scene.environmentIntensity = value ? 0.6 : 0.75;
        drawn = '';
    };

    const resize = () => {
        const { clientWidth, clientHeight } = canvas;
        if (clientWidth === 0 || clientHeight === 0) {
            return;
        }
        // Above 1.75 the frames look the same and laptops drop frames...
        renderer.setPixelRatio(Math.min(window.devicePixelRatio, 1.75));
        renderer.setSize(clientWidth, clientHeight, false);
        camera.aspect = clientWidth / clientHeight;
        drawn = '';
    };

    let drawn = '';
    const draw = () => {
        // Nothing moved, so the last picture still stands. GSAP keeps its own cache on each object it animates...
        const state = JSON.stringify([view, entrance, pointer, pieces], (name, value: unknown) =>
            name === '_gsap' ? undefined : value,
        );
        if (state === drawn) {
            return;
        }
        drawn = state;

        const { clientWidth: width, clientHeight: height } = canvas;
        const distance = view.distance * Math.max(1, view.minAspect / camera.aspect, view.minHeight / height);
        camera.position.set(view.x + pointer.x * 0.35, view.y - pointer.y * 0.25, (view.z + entrance.z) * distance);
        camera.lookAt(0, 0, 0);
        camera.setViewOffset(width, height, -width * view.shiftX, height * view.shiftY, width, height);
        frames.rotation.y = view.turn + entrance.turn + pointer.x * 0.3;

        parts.forEach((part, i) => {
            const { x, y, z, pitch, yaw, roll, scale } = pieces[i];
            part.position.set(x, y, z);
            part.rotation.set(pitch, yaw, roll);
            part.scale.setScalar(scale);
            part.visible = scale > 0.02;
        });

        renderer.render(scene, camera);
    };

    const dispose = () => {
        strips.forEach((strip) => strip.geometry.dispose());
        whole.dispose();
        plain.dispose();
        accent.dispose();
        key.dispose();
        environment.dispose();
        renderer.dispose();
        renderer.forceContextLoss();
    };

    setDark(dark);
    resize();

    return { view, entrance, pointer, pieces, placements, setDark, resize, draw, dispose };
}
