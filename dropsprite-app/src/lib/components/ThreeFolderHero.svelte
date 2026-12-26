<script lang="ts">
	import { onMount } from 'svelte';

	type ActiveCase = 'nordic' | 'harbor' | 'wire';
	let { activeCase = 'nordic' }: { activeCase?: ActiveCase } = $props();

	let containerEl = $state<HTMLDivElement | null>(null);
	let showFallback = $state(true);
	let currentCaseRef: ActiveCase = 'nordic';

	$effect(() => {
		currentCaseRef = activeCase;
	});

	onMount(() => {
		const host = containerEl;
		if (!host) return;

		let disposed = false;
		let cleanupFn: (() => void) | null = null;

		void (async () => {
			let THREE: typeof import('three');
			try {
				THREE = await import('three');
			} catch {
				return;
			}
			if (disposed || !containerEl) return;

			let renderer: InstanceType<typeof THREE.WebGLRenderer>;
			try {
				renderer = new THREE.WebGLRenderer({
					antialias: true,
					alpha: true,
					powerPreference: 'high-performance'
				});
			} catch {
				return;
			}

			const width = host.clientWidth || 520;
			const height = host.clientHeight || 390;
			renderer.setPixelRatio(Math.min(window.devicePixelRatio || 1, 2));
			renderer.setSize(width, height);
			renderer.toneMapping = THREE.ACESFilmicToneMapping;
			renderer.toneMappingExposure = 1.12;

			const canvas = renderer.domElement;
			canvas.setAttribute('role', 'img');
			canvas.setAttribute(
				'aria-label',
				'Interactive 3D DropSprite smart folder. Move cursor to tilt and click the invoice tabs below to inspect verified, warning, and blocked states.'
			);
			canvas.style.width = '100%';
			canvas.style.height = '100%';
			canvas.style.display = 'block';
			host.appendChild(canvas);
			showFallback = false;

			const scene = new THREE.Scene();
			const camera = new THREE.PerspectiveCamera(44, width / height, 0.1, 100);
			camera.position.set(0, 0.3, 6.0);

			scene.add(new THREE.HemisphereLight(0xf8fbff, 0x1e3a8a, 1.35));

			const keyLight = new THREE.DirectionalLight(0xffffff, 2.35);
			keyLight.position.set(4.5, 6.0, 5.2);
			scene.add(keyLight);

			const rimLight = new THREE.DirectionalLight(0x60a5fa, 2.0);
			rimLight.position.set(-5.0, 2.6, -3.5);
			scene.add(rimLight);

			const sparkLight = new THREE.PointLight(0xf97316, 2.9, 12);
			sparkLight.position.set(3.0, -1.0, 3.0);
			scene.add(sparkLight);

			const roundedRect = (w: number, h: number, r: number) => {
				const x = -w / 2;
				const y = -h / 2;
				const s = new THREE.Shape();
				s.moveTo(x + r, y);
				s.lineTo(x + w - r, y);
				s.quadraticCurveTo(x + w, y, x + w, y + r);
				s.lineTo(x + w, y + h - r);
				s.quadraticCurveTo(x + w, y + h, x + w - r, y + h);
				s.lineTo(x + r, y + h);
				s.quadraticCurveTo(x, y + h, x, y + h - r);
				s.lineTo(x, y + r);
				s.quadraticCurveTo(x, y, x + r, y);
				return s;
			};

			const folderBackShape = (w: number, h: number, r: number) => {
				const x = -w / 2;
				const y = -h / 2;
				const s = new THREE.Shape();
				s.moveTo(x + r, y);
				s.lineTo(x + w - r, y);
				s.quadraticCurveTo(x + w, y, x + w, y + r);
				s.lineTo(x + w, y + h - r - 0.24);
				s.quadraticCurveTo(x + w, y + h - 0.24, x + w - r, y + h - 0.24);
				s.lineTo(x + w * 0.42, y + h - 0.24);
				s.quadraticCurveTo(x + w * 0.34, y + h - 0.24, x + w * 0.28, y + h - 0.05);
				s.lineTo(x + w * 0.22, y + h);
				s.lineTo(x + r, y + h);
				s.quadraticCurveTo(x, y + h, x, y + h - r);
				s.lineTo(x, y + r);
				s.quadraticCurveTo(x, y, x + r, y);
				return s;
			};

			const rootGroup = new THREE.Group();
			rootGroup.rotation.set(0.14, -0.34, 0.02);
			scene.add(rootGroup);

			// Back beveled Deep Sapphire wall
			const backGeo = new THREE.ExtrudeGeometry(folderBackShape(3.05, 2.26, 0.24), {
				depth: 0.1,
				bevelEnabled: true,
				bevelSegments: 5,
				steps: 1,
				bevelSize: 0.06,
				bevelThickness: 0.06
			});
			backGeo.center();
			const backMesh = new THREE.Mesh(
				backGeo,
				new THREE.MeshPhysicalMaterial({
					color: 0x0f2557,
					roughness: 0.24,
					metalness: 0.18,
					clearcoat: 0.78,
					clearcoatRoughness: 0.14
				})
			);
			backMesh.position.set(0, 0.08, -0.46);
			rootGroup.add(backMesh);

			// 3 tactile ceramic-white invoice sheets
			const sheets: InstanceType<typeof THREE.Group>[] = [];
			const sheetGeo = new THREE.ExtrudeGeometry(roundedRect(2.38, 1.88, 0.12), {
				depth: 0.035,
				bevelEnabled: true,
				bevelSegments: 3,
				bevelSize: 0.015,
				bevelThickness: 0.015
			});
			sheetGeo.center();

			const sheetConfigs = [
				{ x: -0.22, y: 0.36, z: -0.24, rz: 0.09, stripe: 0x93c5fd },
				{ x: 0.02, y: 0.56, z: -0.06, rz: -0.03, stripe: 0xf97316 },
				{ x: 0.22, y: 0.28, z: 0.1, rz: -0.09, stripe: 0x10b981 }
			];

			for (const cfg of sheetConfigs) {
				const g = new THREE.Group();
				g.add(
					new THREE.Mesh(
						sheetGeo,
						new THREE.MeshPhysicalMaterial({
							color: 0xf8fafc,
							roughness: 0.34,
							metalness: 0.02,
							clearcoat: 0.3
						})
					)
				);
				const bar = new THREE.Mesh(
					new THREE.BoxGeometry(0.95, 0.12, 0.045),
					new THREE.MeshStandardMaterial({ color: cfg.stripe, roughness: 0.28 })
				);
				bar.position.set(-0.52, 0.62, 0.03);
				g.add(bar);

				for (let r = 0; r < 3; r++) {
					const line = new THREE.Mesh(
						new THREE.BoxGeometry(r === 2 ? 1.08 : 1.72, 0.065, 0.035),
						new THREE.MeshStandardMaterial({ color: 0xcbd5e1, roughness: 0.5 })
					);
					line.position.set(r === 2 ? -0.32 : 0, 0.28 - r * 0.22, 0.025);
					g.add(line);
				}

				g.position.set(cfg.x, cfg.y, cfg.z);
				g.rotation.z = cfg.rz;
				g.userData = { baseY: cfg.y, baseX: cfg.x, baseZ: cfg.z, baseRz: cfg.rz };
				rootGroup.add(g);
				sheets.push(g);
			}

			// Frosted translucent Royal Cobalt front pocket
			const frontGeo = new THREE.ExtrudeGeometry(roundedRect(3.08, 1.76, 0.24), {
				depth: 0.09,
				bevelEnabled: true,
				bevelSegments: 6,
				bevelSize: 0.07,
				bevelThickness: 0.07
			});
			frontGeo.center();
			const frontMesh = new THREE.Mesh(
				frontGeo,
				new THREE.MeshPhysicalMaterial({
					color: 0x1d4ed8,
					roughness: 0.15,
					metalness: 0.08,
					transmission: 0.42,
					thickness: 0.6,
					ior: 1.45,
					clearcoat: 1.0,
					clearcoatRoughness: 0.1,
					opacity: 0.94,
					transparent: true
				})
			);
			frontMesh.position.set(0, -0.34, 0.36);
			frontMesh.rotation.x = -0.11;
			rootGroup.add(frontMesh);

			// Embossed white checkmark on front pocket
			const checkGroup = new THREE.Group();
			const checkMat = new THREE.MeshPhysicalMaterial({
				color: 0xffffff,
				roughness: 0.18,
				metalness: 0.05,
				clearcoat: 0.85
			});
			const leg1 = new THREE.Mesh(new THREE.BoxGeometry(0.42, 0.12, 0.07), checkMat);
			leg1.position.set(-0.22, -0.06, 0);
			leg1.rotation.z = -Math.PI / 4;
			const leg2 = new THREE.Mesh(new THREE.BoxGeometry(0.82, 0.12, 0.07), checkMat);
			leg2.position.set(0.18, 0.12, 0);
			leg2.rotation.z = Math.PI / 4;
			checkGroup.add(leg1, leg2);
			checkGroup.position.set(0, -0.32, 0.51);
			checkGroup.rotation.x = -0.11;
			rootGroup.add(checkGroup);

			// Floating Signal Tangerine verification cube
			const sparkCube = new THREE.Mesh(
				new THREE.BoxGeometry(0.44, 0.44, 0.44),
				new THREE.MeshPhysicalMaterial({
					color: 0xf97316,
					roughness: 0.2,
					metalness: 0.2,
					clearcoat: 1.0,
					clearcoatRoughness: 0.08
				})
			);
			sparkCube.position.set(2.02, 0.96, 0.62);
			sparkCube.rotation.set(0.55, 0.62, 0.2);
			rootGroup.add(sparkCube);

			// Small floating cobalt orb
			const pearl = new THREE.Mesh(
				new THREE.SphereGeometry(0.21, 32, 32),
				new THREE.MeshPhysicalMaterial({
					color: 0x3b82f6,
					roughness: 0.12,
					metalness: 0.18,
					clearcoat: 1.0
				})
			);
			pearl.position.set(-1.92, 1.04, -0.2);
			rootGroup.add(pearl);

			// Orbital status ring (Emerald / Amber / Crimson)
			const ringMat = new THREE.MeshPhysicalMaterial({
				color: 0x10b981,
				roughness: 0.15,
				metalness: 0.42,
				transparent: true,
				opacity: 0.78
			});
			const orbitRing = new THREE.Mesh(new THREE.TorusGeometry(2.38, 0.036, 16, 96), ringMat);
			orbitRing.rotation.set(Math.PI / 2.25, 0.22, 0);
			orbitRing.position.set(0, -0.05, -0.05);
			rootGroup.add(orbitRing);

			// Translucent Crimson hexagonal shield (appears on 'wire' blocked case)
			const shieldMesh = new THREE.Mesh(
				new THREE.CylinderGeometry(1.18, 1.18, 0.08, 6),
				new THREE.MeshPhysicalMaterial({
					color: 0xf43f5e,
					roughness: 0.14,
					metalness: 0.16,
					transmission: 0.55,
					transparent: true,
					opacity: 0.9,
					clearcoat: 1.0
				})
			);
			shieldMesh.rotation.x = Math.PI / 2;
			shieldMesh.position.set(0, -0.08, 1.18);
			shieldMesh.scale.setScalar(0.001);
			rootGroup.add(shieldMesh);

			// Soft floor contact shadow disc
			const shadowDisc = new THREE.Mesh(
				new THREE.CircleGeometry(2.15, 48),
				new THREE.MeshBasicMaterial({ color: 0x0b1220, transparent: true, opacity: 0.09 })
			);
			shadowDisc.rotation.x = -Math.PI / 2;
			shadowDisc.position.set(0, -1.78, 0);
			rootGroup.add(shadowDisc);

			// Pointer parallax & hover cursor feedback
			const pointer = { x: 0, y: 0, tx: 0, ty: 0 };
			const raycaster = new THREE.Raycaster();
			const ndc = new THREE.Vector2();

			const onMove = (e: PointerEvent) => {
				const rect = host.getBoundingClientRect();
				const nx = ((e.clientX - rect.left) / rect.width) * 2 - 1;
				const ny = -((e.clientY - rect.top) / rect.height) * 2 + 1;
				pointer.tx = Math.max(-1, Math.min(1, nx));
				pointer.ty = Math.max(-1, Math.min(1, ny));
				ndc.set(nx, ny);
				raycaster.setFromCamera(ndc, camera);
				const hits = raycaster.intersectObjects([frontMesh, backMesh, sparkCube], false);
				host.style.cursor = hits.length > 0 ? 'pointer' : 'grab';
			};

			const onLeave = () => {
				pointer.tx = 0;
				pointer.ty = 0;
				host.style.cursor = 'auto';
			};

			host.addEventListener('pointermove', onMove);
			host.addEventListener('pointerleave', onLeave);

			const resizeObs = new ResizeObserver((entries) => {
				for (const entry of entries) {
					const cw = Math.max(240, entry.contentRect.width);
					const ch = Math.max(240, entry.contentRect.height);
					camera.aspect = cw / ch;
					camera.updateProjectionMatrix();
					renderer.setSize(cw, ch);
				}
			});
			resizeObs.observe(host);

			const reduced = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
			const startMs = performance.now();
			const targetColor = new THREE.Color();
			let rafId = 0;

			function renderFrame() {
				const t = (performance.now() - startMs) * 0.001;
				const st = currentCaseRef;

				pointer.x += (pointer.tx - pointer.x) * 0.06;
				pointer.y += (pointer.ty - pointer.y) * 0.06;

				if (!reduced) {
					rootGroup.position.y = Math.sin(t * 1.1) * 0.09;
					rootGroup.rotation.y = -0.34 + pointer.x * 0.28 + Math.sin(t * 0.5) * 0.06;
					rootGroup.rotation.x = 0.14 - pointer.y * 0.16;

					const cubeSpeed = st === 'harbor' ? 1.15 : 0.45;
					sparkCube.rotation.x = 0.55 + t * cubeSpeed;
					sparkCube.rotation.y = 0.62 + t * (cubeSpeed * 1.2);
					sparkCube.position.y = 0.96 + Math.sin(t * 1.65) * 0.12;

					pearl.position.y = 1.04 + Math.cos(t * 1.4) * 0.1;
					orbitRing.rotation.z = t * (st === 'wire' ? 0.9 : 0.24);
				}

				sheets.forEach((s, idx) => {
					const base = s.userData as { baseY: number; baseX: number; baseZ: number; baseRz: number };
					let targetY = base.baseY + (reduced ? 0 : Math.sin(t * 1.05 + idx * 0.9) * 0.045);
					let targetX = base.baseX;
					let targetZ = base.baseZ;
					let targetRz = base.baseRz;

					if (st === 'nordic') {
						// Verified invoice rises cleanly above the pocket
						targetY = base.baseY + (idx === 2 ? 0.56 : 0.12);
						targetRz = idx === 2 ? 0 : base.baseRz * 0.7;
					} else if (st === 'harbor') {
						// Flagged bank-swap invoice pops forward for attention
						targetY = base.baseY + (idx === 1 ? 0.44 : -0.04);
						targetZ = base.baseZ + (idx === 1 ? 0.34 : 0);
						targetRz = idx === 1 ? 0.08 : base.baseRz;
					} else if (st === 'wire') {
						// Suspicious PDF deflects away behind the crimson shield
						targetX = idx === 1 ? 1.1 : base.baseX;
						targetY = idx === 1 ? base.baseY + 0.08 : base.baseY;
						targetRz = idx === 1 ? -0.44 : base.baseRz;
					}

					s.position.y += (targetY - s.position.y) * 0.09;
					s.position.x += (targetX - s.position.x) * 0.09;
					s.position.z += (targetZ - s.position.z) * 0.09;
					s.rotation.z += (targetRz - s.rotation.z) * 0.09;
				});

				const hex = st === 'nordic' ? 0x10b981 : st === 'harbor' ? 0xf59e0b : 0xf43f5e;
				targetColor.setHex(hex);
				ringMat.color.lerp(targetColor, 0.08);

				const targetShield = st === 'wire' ? 1.0 : 0.001;
				const ns = shieldMesh.scale.x + (targetShield - shieldMesh.scale.x) * 0.12;
				shieldMesh.scale.setScalar(ns);
				shieldMesh.visible = ns > 0.02;

				renderer.render(scene, camera);
				if (!reduced) rafId = requestAnimationFrame(renderFrame);
			}

			renderFrame();

			cleanupFn = () => {
				cancelAnimationFrame(rafId);
				resizeObs.disconnect();
				host.removeEventListener('pointermove', onMove);
				host.removeEventListener('pointerleave', onLeave);
				scene.traverse((obj) => {
					const mesh = obj as InstanceType<typeof THREE.Mesh>;
					if (mesh.geometry) mesh.geometry.dispose();
					const mat = mesh.material;
					if (Array.isArray(mat)) mat.forEach((m) => m.dispose());
					else if (mat) mat.dispose();
				});
				renderer.dispose();
				if (canvas.parentNode === host) host.removeChild(canvas);
			};
		})();

		return () => {
			disposed = true;
			cleanupFn?.();
		};
	});
</script>

<div class="relative h-[310px] w-full sm:h-[360px] lg:h-[395px]" bind:this={containerEl}>
	{#if showFallback}
		<img
			src="/images/bento-3d-folder.webp"
			alt="Translucent royal cobalt 3D smart folder with floating invoice sheets"
			class="h-full w-full object-contain"
		/>
	{/if}
</div>
