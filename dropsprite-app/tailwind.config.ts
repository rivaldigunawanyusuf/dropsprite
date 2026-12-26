import type { Config } from 'tailwindcss';

const config: Config = {
	darkMode: ['selector', '[data-theme="dark"]'],
	content: ['./src/**/*.{html,js,svelte,ts}'],
	theme: {
		extend: {
			colors: {
				canvas: 'var(--ds-bg-canvas)',
				surface: 'var(--ds-bg-surface)',
				elevated: 'var(--ds-bg-elevated)',
				'surface-inset': 'var(--ds-bg-inset)',
				line: 'var(--ds-border-subtle)',
				'line-strong': 'var(--ds-border-control)',
				ink: 'var(--ds-ink-primary)',
				'ink-secondary': 'var(--ds-ink-secondary)',
				'ink-muted': 'var(--ds-ink-muted)',
				/* Primary brand token (Royal Cobalt) — aliased to spruce too for smooth internal migration */
				brand: {
					DEFAULT: 'var(--ds-brand)',
					hover: 'var(--ds-brand-hover)',
					soft: 'var(--ds-brand-soft)',
					ink: 'var(--ds-brand-ink)',
					border: 'var(--ds-brand-border)'
				},
				spark: {
					DEFAULT: 'var(--ds-spark)',
					ink: 'var(--ds-spark-ink)',
					soft: 'var(--ds-spark-soft)',
					border: 'var(--ds-spark-border)'
				},
				spruce: {
					DEFAULT: 'var(--ds-brand)',
					hover: 'var(--ds-brand-hover)',
					soft: 'var(--ds-brand-soft)',
					ink: 'var(--ds-brand-ink)'
				},
				ok: {
					DEFAULT: 'var(--ds-ok)',
					soft: 'var(--ds-ok-soft)',
					border: 'var(--ds-ok-border)'
				},
				amber: {
					accent: 'var(--ds-amber)',
					soft: 'var(--ds-amber-soft)',
					border: 'var(--ds-amber-border)'
				},
				danger: {
					DEFAULT: 'var(--ds-danger)',
					soft: 'var(--ds-danger-soft)',
					border: 'var(--ds-danger-border)'
				},
				showcase: {
					bg: '#070B14',
					surface: '#0F1624',
					ink: '#F4F7FC',
					muted: '#9FB1CC'
				}
			},
			fontFamily: {
				sans: ['"Plus Jakarta Sans"', 'ui-sans-serif', 'system-ui', 'sans-serif'],
				display: ['"Bricolage Grotesque"', 'ui-sans-serif', 'system-ui', 'sans-serif'],
				mono: ['"JetBrains Mono"', 'ui-monospace', 'SFMono-Regular', 'monospace']
			},
			borderRadius: {
				card: '18px',
				panel: '24px',
				control: '12px',
				chip: '7px'
			},
			boxShadow: {
				xs: '0 1px 2px rgba(11, 18, 32, 0.05)',
				card: '0 4px 18px -4px rgba(11, 18, 32, 0.08), 0 1px 3px rgba(11, 18, 32, 0.04)',
				float: '0 24px 56px -14px rgba(11, 18, 32, 0.18), 0 6px 16px -4px rgba(29, 78, 216, 0.08)',
				cobalt: '0 10px 28px -8px rgba(29, 78, 216, 0.42)'
			}
		}
	},
	plugins: []
};

export default config;
