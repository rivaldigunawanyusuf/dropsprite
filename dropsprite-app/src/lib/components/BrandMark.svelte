<script lang="ts">
	let { size = 34, inverted = false }: { size?: number; inverted?: boolean } = $props();
</script>

<!-- Sculptural isometric 3D layered folder-prism logo: no boxy wrapper -->
<svg
	width={size}
	height={size}
	viewBox="0 0 40 40"
	fill="none"
	aria-hidden="true"
	class="shrink-0"
>
	<defs>
		<linearGradient id="ds-front-cobalt" x1="6" y1="16" x2="34" y2="36" gradientUnits="userSpaceOnUse">
			<stop offset="0%" stop-color="#3B82F6" />
			<stop offset="100%" stop-color="#1D4ED8" />
		</linearGradient>
		<linearGradient id="ds-back-navy" x1="6" y1="6" x2="34" y2="28" gradientUnits="userSpaceOnUse">
			<stop offset="0%" stop-color={inverted ? '#60A5FA' : '#1E3A8A'} />
			<stop offset="100%" stop-color={inverted ? '#1D4ED8' : '#0B1B46'} />
		</linearGradient>
	</defs>

	<!-- Isometric back folder wall -->
	<path
		d="M6 12.2C6 10.6 7.1 9.2 8.7 8.9L16.3 7.6C17.2 7.4 18.1 7.7 18.8 8.3L21.3 10.6L31.4 10.6C33 10.6 34.2 11.9 34 13.5L32.1 29.8L6 29.8V12.2Z"
		fill="url(#ds-back-navy)"
	/>

	<!-- Floating ceramic invoice sheet with Signal Tangerine dog-ear fold -->
	<path
		d="M11.5 11.5C11.5 10.1 12.6 9 14 9H23.2L29.5 15.3V26.5H11.5V11.5Z"
		fill="#FFFFFF"
	/>
	<path d="M23.2 9L29.5 15.3H24.7C23.9 15.3 23.2 14.6 23.2 13.8V9Z" fill="#F97316" />

	<!-- Sculpted front beveled Royal Cobalt folder pocket -->
	<path
		d="M4.5 18.8C4.5 17 6 15.5 7.8 15.5H32.2C34 15.5 35.5 17 35.5 18.8L33.8 31.3C33.5 33.4 31.7 35 29.6 35H10.4C8.3 35 6.5 33.4 6.2 31.3L4.5 18.8Z"
		fill="url(#ds-front-cobalt)"
	/>

	<!-- Specular top bevel edge -->
	<path
		d="M6.8 16.4H33.2"
		stroke="#BFDBFE"
		stroke-opacity="0.7"
		stroke-width="1.2"
		stroke-linecap="round"
	/>

	<!-- Crisp white precision notch / checkmark spark -->
	<path
		d="M15.4 25.1L18.7 28.4L25.2 21.8"
		stroke="#FFFFFF"
		stroke-width="2.5"
		stroke-linecap="round"
		stroke-linejoin="round"
	/>
</svg>
