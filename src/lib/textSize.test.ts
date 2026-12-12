import { describe, expect, it } from 'vitest';
import {
	INTERFACE_SIZES,
	LARGEST_INTERFACE,
	nearestSize,
	READING_SIZES,
	percent,
	sizeIn,
	sizeKey,
	stepSize
} from './textSize.svelte.js';

const key = (k: string, mods: Partial<KeyboardEvent> = {}) => ({
	key: k,
	ctrlKey: false,
	metaKey: false,
	altKey: false,
	shiftKey: false,
	...mods
});

describe('the sizes of the interface and of the text being read', () => {
	it('both offer the usual size, and the interface goes to one and a half times', () => {
		expect(INTERFACE_SIZES).toContain(1);
		expect(READING_SIZES).toContain(1);
		expect(LARGEST_INTERFACE).toBe(1.5);
		expect([...INTERFACE_SIZES].sort((a, b) => a - b)).toEqual([...INTERFACE_SIZES]);
	});

	it('reads back only a size it offers', () => {
		expect(sizeIn(INTERFACE_SIZES, 1.25)).toBe(1.25);
		expect(sizeIn(INTERFACE_SIZES, 1.3)).toBeNull();
		expect(sizeIn(INTERFACE_SIZES, '1.25')).toBeNull();
		expect(sizeIn(READING_SIZES, null)).toBeNull();
	});

	it('steps one size up or down, and stays at either end', () => {
		expect(stepSize(INTERFACE_SIZES, 1, 1)).toBe(1.1);
		expect(stepSize(INTERFACE_SIZES, 1, -1)).toBe(0.9);
		expect(stepSize(INTERFACE_SIZES, 1.5, 1)).toBe(1.5);
		expect(stepSize(INTERFACE_SIZES, 0.8, -1)).toBe(0.8);
		// A size between two steps goes to the nearer one in that direction.
		expect(stepSize(INTERFACE_SIZES, 1.2, 1)).toBe(1.25);
		expect(stepSize(INTERFACE_SIZES, 1.2, -1)).toBe(1.1);
	});

	it('follows a system scale with the nearest size offered, up to the largest', () => {
		expect(nearestSize(INTERFACE_SIZES, 1)).toBe(1);
		expect(nearestSize(INTERFACE_SIZES, 1.3)).toBe(1.25);
		expect(nearestSize(INTERFACE_SIZES, 2.25)).toBe(1.5);
		expect(nearestSize(INTERFACE_SIZES, 0.5)).toBe(0.8);
		expect(nearestSize(INTERFACE_SIZES, Number.NaN)).toBe(1);
		expect(nearestSize(INTERFACE_SIZES, 0)).toBe(1);
	});

	it('takes Ctrl with +, = and −, and 0, and ⌘ on a Mac', () => {
		expect(sizeKey(key('+', { ctrlKey: true }), false)).toBe('larger');
		expect(sizeKey(key('=', { ctrlKey: true }), false)).toBe('larger');
		expect(sizeKey(key('-', { ctrlKey: true }), false)).toBe('smaller');
		expect(sizeKey(key('0', { ctrlKey: true }), false)).toBe('usual');
		expect(sizeKey(key('=', { metaKey: true }), true)).toBe('larger');
		// Not Ctrl on a Mac, nor ⌘ elsewhere, nor with Alt, nor without the modifier.
		expect(sizeKey(key('=', { ctrlKey: true }), true)).toBeNull();
		expect(sizeKey(key('=', { metaKey: true }), false)).toBeNull();
		expect(sizeKey(key('=', { ctrlKey: true, altKey: true }), false)).toBeNull();
		expect(sizeKey(key('=', { metaKey: true, ctrlKey: true }), true)).toBeNull();
		// Where + is Shift and =, Shift is part of the key.
		expect(sizeKey(key('+', { ctrlKey: true, shiftKey: true }), false)).toBe('larger');
		expect(sizeKey(key('0'), false)).toBeNull();
		expect(sizeKey(key('n', { ctrlKey: true }), false)).toBeNull();
	});

	it('writes a size as each language writes a percentage', () => {
		expect(percent(1.25, 'en')).toBe('125%');
		expect(percent(1.1, 'fr')).toMatch(/^110\s%$/u);
	});
});
