import { describe, expect, it } from 'vitest';
import { dayGroup, groupNotes, titleFrom } from './text';

describe('titleFrom', () => {
	it('skips blank lines', () => {
		expect(titleFrom('\n\n   \n  hello world\n')).toBe('hello world');
	});

	it('collapses inner whitespace', () => {
		expect(titleFrom('a   b\t\nc')).toBe('a b');
	});

	it('cuts to 60 characters', () => {
		expect(titleFrom('a'.repeat(61))).toBe('a'.repeat(60));
	});

	it('returns empty string for empty input', () => {
		expect(titleFrom('')).toBe('');
	});
});

describe('dayGroup', () => {
	const now = new Date(2026, 10, 19, 0, 10).getTime();

	it('uses calendar days, not 24 hour windows', () => {
		expect(dayGroup(new Date(2026, 10, 19, 0, 5).getTime(), now)).toBe('Today');
		expect(dayGroup(new Date(2026, 10, 18, 23, 50).getTime(), now)).toBe('Yesterday');
		expect(dayGroup(new Date(2026, 10, 18, 0, 0).getTime(), now)).toBe('Yesterday');
		expect(dayGroup(new Date(2026, 10, 17, 23, 59).getTime(), now)).toBe('Earlier');
	});
});

describe('groupNotes', () => {
	const now = new Date(2026, 10, 19, 12, 0).getTime();
	const today = new Date(2026, 10, 19, 9, 0).getTime();
	const old = new Date(2026, 9, 1).getTime();
	const note = (id: number, pinned: boolean, section: string | null, updated_at: number) => ({ id, pinned, section, updated_at });

	it('orders pinned, sections A-Z, then days', () => {
		const groups = groupNotes(
			[note(1, false, 'work', today), note(2, true, 'work', today), note(3, false, null, today), note(4, false, 'Admin', old), note(5, false, null, old), note(6, false, 'work', old)],
			now
		);
		expect(groups.map((g) => [g.label, g.items.map((n) => n.id)])).toEqual([
			['Pinned', [2]],
			['Admin', [4]],
			['work', [1, 6]],
			['Today', [3]],
			['Earlier', [5]]
		]);
	});

	it('keeps a section named like a day apart from the day group', () => {
		const groups = groupNotes([note(1, false, 'Today', today), note(2, false, null, today)], now);
		expect(groups.map((g) => g.key)).toEqual(['section:Today', 'day:Today']);
	});
});
